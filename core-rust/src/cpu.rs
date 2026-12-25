//! A small, deterministic interpreter for the draft X8A7 v0.1 ISA.

use crate::bus::{Bus, BusError, RamBus};
use crate::isa::{Opcode, INSTRUCTION_BYTES};
use core::fmt;

/// Selects the native word width of an X8A7 processor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CpuMode {
    Bits32,
    Bits64,
}

impl CpuMode {
    const fn word_bits(self) -> u32 {
        match self {
            Self::Bits32 => 32,
            Self::Bits64 => 64,
        }
    }

    const fn word_bytes(self) -> usize {
        (self.word_bits() / 8) as usize
    }

    const fn mask(self) -> u64 {
        match self {
            Self::Bits32 => u32::MAX as u64,
            Self::Bits64 => u64::MAX,
        }
    }
}

/// Arithmetic status flags.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CpuFlags {
    pub zero: bool,
    pub negative: bool,
    pub carry: bool,
    pub overflow: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepOutcome {
    Executed,
    Halted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunOutcome {
    Halted { steps: usize },
    StepLimitReached { steps: usize },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CpuError {
    UnknownOpcode(u8),
    UnalignedProgramCounter(u64),
    AddressOverflow,
    MemoryAccessOutOfBounds { address: u64, width: usize },
    BusFault(BusError),
}

impl fmt::Display for CpuError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownOpcode(opcode) => write!(formatter, "unknown X8A7 opcode 0x{opcode:02X}"),
            Self::UnalignedProgramCounter(pc) => {
                write!(formatter, "program counter 0x{pc:X} is not 4-byte aligned")
            }
            Self::AddressOverflow => formatter.write_str("X8A7 address calculation overflowed"),
            Self::MemoryAccessOutOfBounds { address, width } => write!(
                formatter,
                "memory access at 0x{address:X} ({width} bytes) is outside mapped memory"
            ),
            Self::BusFault(error) => write!(formatter, "{error}"),
        }
    }
}

impl std::error::Error for CpuError {}

/// X8A7 has 32 integer registers. Register r0 is permanently zero.
pub struct Cpu {
    registers: [u64; 32],
    program_counter: u64,
    mode: CpuMode,
    flags: CpuFlags,
    halted: bool,
}

impl Cpu {
    #[must_use]
    pub const fn new(mode: CpuMode) -> Self {
        Self {
            registers: [0; 32],
            program_counter: 0,
            mode,
            flags: CpuFlags {
                zero: false,
                negative: false,
                carry: false,
                overflow: false,
            },
            halted: false,
        }
    }

    #[must_use]
    pub const fn mode(&self) -> CpuMode {
        self.mode
    }

    #[must_use]
    pub const fn program_counter(&self) -> u64 {
        self.program_counter
    }

    #[must_use]
    pub const fn flags(&self) -> CpuFlags {
        self.flags
    }

    #[must_use]
    pub const fn is_halted(&self) -> bool {
        self.halted
    }

    /// Read a general-purpose register. Returns None for an invalid index.
    #[must_use]
    pub fn register(&self, index: u8) -> Option<u64> {
        self.registers.get(index as usize).copied()
    }

    /// Fetch and execute one instruction from a plain RAM slice.
    pub fn step(&mut self, ram: &mut [u8]) -> Result<StepOutcome, CpuError> {
        let mut bus = RamBus::new(ram);
        self.step_on_bus(&mut bus)
    }

    /// Fetch and execute one instruction using the machine's address bus.
    pub fn step_on_bus<B: Bus>(&mut self, bus: &mut B) -> Result<StepOutcome, CpuError> {
        if self.halted {
            return Ok(StepOutcome::Halted);
        }

        if !self.program_counter.is_multiple_of(INSTRUCTION_BYTES) {
            return Err(CpuError::UnalignedProgramCounter(self.program_counter));
        }

        let instruction_address = self.program_counter;
        let mut instruction_bytes = [0_u8; INSTRUCTION_BYTES as usize];
        bus.read(instruction_address, &mut instruction_bytes)
            .map_err(map_bus_error)?;
        let instruction = u32::from_le_bytes(instruction_bytes);

        let next_pc = self
            .program_counter
            .checked_add(INSTRUCTION_BYTES)
            .ok_or(CpuError::AddressOverflow)?;
        self.program_counter = next_pc;

        let raw_opcode = (instruction >> 26) as u8;
        let opcode = Opcode::try_from(raw_opcode).map_err(CpuError::UnknownOpcode)?;
        let first_register = ((instruction >> 21) & 0x1F) as u8;
        let second_register = ((instruction >> 16) & 0x1F) as u8;
        let third_register = ((instruction >> 11) & 0x1F) as u8;

        match opcode {
            Opcode::Nop => {}
            Opcode::Halt => {
                self.halted = true;
                return Ok(StepOutcome::Halted);
            }
            Opcode::MovI => {
                let immediate = sign_extend(instruction & 0x001F_FFFF, 21) as u64;
                self.write_register(first_register, immediate);
            }
            Opcode::MovHi => {
                let immediate = sign_extend(instruction & 0x001F_FFFF, 21) as u64;
                self.write_register(first_register, immediate << 16);
            }
            Opcode::Mov => {
                let value = self.registers[second_register as usize];
                self.write_register(first_register, value);
            }
            Opcode::Add | Opcode::Sub => {
                let left = self.registers[second_register as usize] & self.mode.mask();
                let right = self.registers[third_register as usize] & self.mode.mask();
                let mask = self.mode.mask();
                let sign_bit = 1_u64 << (self.mode.word_bits() - 1);

                let (result, carry, overflow) = if opcode == Opcode::Add {
                    let wide = u128::from(left) + u128::from(right);
                    let result = (wide as u64) & mask;
                    let carry = wide > u128::from(mask);
                    let overflow = ((!((left) ^ right) & (left ^ result)) & sign_bit) != 0;
                    (result, carry, overflow)
                } else {
                    let result = left.wrapping_sub(right) & mask;
                    let carry = left >= right; // X8A7 SUB sets C when no borrow occurs.
                    let overflow = (((left ^ right) & (left ^ result)) & sign_bit) != 0;
                    (result, carry, overflow)
                };

                self.write_register(first_register, result);
                self.set_arithmetic_flags(result, carry, overflow);
            }
            Opcode::And | Opcode::Or | Opcode::Xor => {
                let left = self.registers[second_register as usize];
                let right = self.registers[third_register as usize];
                let result = match opcode {
                    Opcode::And => left & right,
                    Opcode::Or => left | right,
                    Opcode::Xor => left ^ right,
                    _ => unreachable!(),
                } & self.mode.mask();

                self.write_register(first_register, result);
                self.set_logic_flags(result);
            }
            Opcode::LoadW => {
                let base = self.registers[second_register as usize];
                let offset = (instruction as u16 as i16) as i64;
                let address = add_signed_offset(base, offset)?;
                let value = read_native_word(bus, address, self.mode.word_bytes())?;
                self.write_register(first_register, value);
            }
            Opcode::StoreW => {
                let base = self.registers[second_register as usize];
                let value = self.registers[first_register as usize];
                let offset = (instruction as u16 as i16) as i64;
                let address = add_signed_offset(base, offset)?;
                write_native_word(bus, address, self.mode.word_bytes(), value)?;
            }
            Opcode::Jump => {
                let offset = sign_extend(instruction & 0x03FF_FFFF, 26);
                self.branch_relative(offset)?;
            }
            Opcode::JumpZero | Opcode::JumpNotZero => {
                let value = self.registers[first_register as usize];
                let should_jump = if opcode == Opcode::JumpZero {
                    value == 0
                } else {
                    value != 0
                };

                if should_jump {
                    let offset = sign_extend(instruction & 0xFFFF, 16);
                    self.branch_relative(offset)?;
                }
            }
        }

        Ok(StepOutcome::Executed)
    }

    /// Execute instructions against plain RAM, stopping at HALT or the step limit.
    pub fn run_until_halt(
        &mut self,
        ram: &mut [u8],
        max_steps: usize,
    ) -> Result<RunOutcome, CpuError> {
        let mut bus = RamBus::new(ram);
        self.run_on_bus(&mut bus, max_steps)
    }

    /// Execute instructions using the machine's full address bus.
    pub fn run_on_bus<B: Bus>(
        &mut self,
        bus: &mut B,
        max_steps: usize,
    ) -> Result<RunOutcome, CpuError> {
        for steps in 0..max_steps {
            if self.step_on_bus(bus)? == StepOutcome::Halted {
                return Ok(RunOutcome::Halted { steps: steps + 1 });
            }
        }

        Ok(RunOutcome::StepLimitReached { steps: max_steps })
    }

    fn write_register(&mut self, index: u8, value: u64) {
        if index != 0 {
            self.registers[index as usize] = value & self.mode.mask();
        }
        self.registers[0] = 0;
    }

    fn set_arithmetic_flags(&mut self, result: u64, carry: bool, overflow: bool) {
        self.flags.zero = result == 0;
        self.flags.negative = (result & (1_u64 << (self.mode.word_bits() - 1))) != 0;
        self.flags.carry = carry;
        self.flags.overflow = overflow;
    }

    fn set_logic_flags(&mut self, result: u64) {
        self.flags.zero = result == 0;
        self.flags.negative = (result & (1_u64 << (self.mode.word_bits() - 1))) != 0;
        self.flags.carry = false;
        self.flags.overflow = false;
    }

    fn branch_relative(&mut self, byte_offset: i64) -> Result<(), CpuError> {
        let target = add_signed_offset(self.program_counter, byte_offset)?;
        if !target.is_multiple_of(INSTRUCTION_BYTES) {
            return Err(CpuError::UnalignedProgramCounter(target));
        }
        self.program_counter = target;
        Ok(())
    }
}

fn sign_extend(value: u32, bits: u32) -> i64 {
    let shift = 32 - bits;
    ((value << shift) as i32 >> shift) as i64
}

fn add_signed_offset(base: u64, offset: i64) -> Result<u64, CpuError> {
    if offset < 0 {
        base.checked_sub((-offset) as u64)
    } else {
        base.checked_add(offset as u64)
    }
    .ok_or(CpuError::AddressOverflow)
}

fn map_bus_error(error: BusError) -> CpuError {
    match error {
        BusError::UnmappedAddress { address, width } => {
            CpuError::MemoryAccessOutOfBounds { address, width }
        }
        other => CpuError::BusFault(other),
    }
}

fn read_native_word<B: Bus>(bus: &mut B, address: u64, width: usize) -> Result<u64, CpuError> {
    let mut native_bytes = [0_u8; 8];
    bus.read(address, &mut native_bytes[..width])
        .map_err(map_bus_error)?;
    Ok(u64::from_le_bytes(native_bytes))
}

fn write_native_word<B: Bus>(
    bus: &mut B,
    address: u64,
    width: usize,
    value: u64,
) -> Result<(), CpuError> {
    bus.write(address, &value.to_le_bytes()[..width])
        .map_err(map_bus_error)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::isa::{
        encode_conditional_branch, encode_halt, encode_i21, encode_memory, encode_rrr, Opcode,
    };

    fn write_program(ram: &mut [u8], instructions: &[u32]) {
        for (index, instruction) in instructions.iter().enumerate() {
            let start = index * INSTRUCTION_BYTES as usize;
            ram[start..start + 4].copy_from_slice(&instruction.to_le_bytes());
        }
    }

    #[test]
    fn arithmetic_program_runs_in_both_native_modes() {
        for mode in [CpuMode::Bits32, CpuMode::Bits64] {
            let mut ram = [0_u8; 128];
            write_program(
                &mut ram,
                &[
                    encode_i21(Opcode::MovI, 1, 7),
                    encode_i21(Opcode::MovI, 2, 9),
                    encode_rrr(Opcode::Add, 3, 1, 2),
                    encode_halt(),
                ],
            );

            let mut cpu = Cpu::new(mode);
            assert_eq!(
                cpu.run_until_halt(&mut ram, 20),
                Ok(RunOutcome::Halted { steps: 4 })
            );
            assert_eq!(cpu.register(3), Some(16));
            assert!(cpu.is_halted());
        }
    }

    #[test]
    fn register_zero_is_hardwired_to_zero() {
        let mut ram = [0_u8; 64];
        write_program(
            &mut ram,
            &[
                encode_i21(Opcode::MovI, 0, 123),
                encode_rrr(Opcode::Mov, 1, 0, 0),
                encode_halt(),
            ],
        );

        let mut cpu = Cpu::new(CpuMode::Bits32);
        assert_eq!(
            cpu.run_until_halt(&mut ram, 10),
            Ok(RunOutcome::Halted { steps: 3 })
        );
        assert_eq!(cpu.register(0), Some(0));
        assert_eq!(cpu.register(1), Some(0));
    }

    #[test]
    fn conditional_branch_uses_offset_from_next_instruction() {
        let mut ram = [0_u8; 64];
        write_program(
            &mut ram,
            &[
                encode_i21(Opcode::MovI, 1, 0),
                encode_conditional_branch(Opcode::JumpZero, 1, 4),
                encode_i21(Opcode::MovI, 2, 1),
                encode_i21(Opcode::MovI, 2, 2),
                encode_halt(),
            ],
        );

        let mut cpu = Cpu::new(CpuMode::Bits32);
        assert_eq!(
            cpu.run_until_halt(&mut ram, 10),
            Ok(RunOutcome::Halted { steps: 4 })
        );
        assert_eq!(cpu.register(2), Some(2));
    }

    #[test]
    fn load_store_use_the_native_word_width() {
        for (mode, expected_width) in [(CpuMode::Bits32, 4_usize), (CpuMode::Bits64, 8_usize)] {
            let mut ram = [0_u8; 128];
            write_program(
                &mut ram,
                &[
                    encode_i21(Opcode::MovI, 1, 64),
                    encode_i21(Opcode::MovI, 2, 0x12345),
                    encode_memory(Opcode::StoreW, 2, 1, 0),
                    encode_memory(Opcode::LoadW, 3, 1, 0),
                    encode_halt(),
                ],
            );

            let mut cpu = Cpu::new(mode);
            assert_eq!(
                cpu.run_until_halt(&mut ram, 10),
                Ok(RunOutcome::Halted { steps: 5 })
            );
            assert_eq!(cpu.register(3), Some(0x12345));
            assert_eq!(
                &ram[64..64 + expected_width],
                &0x12345_u64.to_le_bytes()[..expected_width]
            );
        }
    }

    #[test]
    fn arithmetic_sets_zero_and_carry_flags() {
        let mut ram = [0_u8; 64];
        write_program(
            &mut ram,
            &[
                encode_i21(Opcode::MovI, 1, -1),
                encode_i21(Opcode::MovI, 2, 1),
                encode_rrr(Opcode::Add, 3, 1, 2),
                encode_halt(),
            ],
        );

        let mut cpu = Cpu::new(CpuMode::Bits32);
        assert_eq!(
            cpu.run_until_halt(&mut ram, 10),
            Ok(RunOutcome::Halted { steps: 4 })
        );
        assert_eq!(cpu.register(3), Some(0));
        assert!(cpu.flags().zero);
        assert!(cpu.flags().carry);
    }

    #[test]
    fn out_of_bounds_native_word_access_is_reported() {
        let mut ram = [0_u8; 128];
        write_program(
            &mut ram,
            &[
                encode_i21(Opcode::MovI, 1, 127),
                encode_i21(Opcode::MovI, 2, 1),
                encode_memory(Opcode::StoreW, 2, 1, 0),
                encode_halt(),
            ],
        );

        let mut cpu = Cpu::new(CpuMode::Bits64);
        assert_eq!(
            cpu.run_until_halt(&mut ram, 10),
            Err(CpuError::MemoryAccessOutOfBounds {
                address: 127,
                width: 8,
            })
        );
    }
}
