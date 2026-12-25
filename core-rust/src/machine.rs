//! The X8A7 system: CPU, address bus, RAM, and mapped hardware devices.

use crate::bus::{BusDevice, BusError, SystemBus};
use crate::devices::{
    Keyboard, SystemTimer, TextConsole, KEYBOARD_BASE, STANDARD_DEVICE_WINDOW_SIZE,
    SYSTEM_TIMER_BASE, TEXT_CONSOLE_BASE,
};
use crate::{Cpu, CpuError, CpuMode, RunOutcome, StepOutcome};
use core::any::Any;
use core::fmt;

/// Errors returned while creating or operating a virtual X8A7 machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MachineError {
    Bus(BusError),
    ProgramTooLarge {
        image_bytes: usize,
        ram_bytes: usize,
    },
    Cpu(CpuError),
}

impl fmt::Display for MachineError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bus(error) => write!(formatter, "{error}"),
            Self::ProgramTooLarge {
                image_bytes,
                ram_bytes,
            } => write!(
                formatter,
                "program image ({image_bytes} bytes) does not fit in virtual RAM ({ram_bytes} bytes)"
            ),
            Self::Cpu(error) => write!(formatter, "{error}"),
        }
    }
}

impl std::error::Error for MachineError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Bus(error) => Some(error),
            Self::Cpu(error) => Some(error),
            Self::ProgramTooLarge { .. } => None,
        }
    }
}

impl From<BusError> for MachineError {
    fn from(error: BusError) -> Self {
        Self::Bus(error)
    }
}

impl From<CpuError> for MachineError {
    fn from(error: CpuError) -> Self {
        Self::Cpu(error)
    }
}

/// An X8A7 computer: one processor connected to its system bus.
pub struct Machine {
    cpu: Cpu,
    bus: SystemBus,
}

impl Machine {
    /// Create a machine with the requested native CPU mode and RAM size.
    pub fn new(mode: CpuMode, ram_bytes: usize) -> Result<Self, MachineError> {
        Ok(Self {
            cpu: Cpu::new(mode),
            bus: SystemBus::new(ram_bytes)?,
        })
    }

    /// Create a machine with the first standard console, keyboard, and timer.
    pub fn new_with_standard_devices(
        mode: CpuMode,
        ram_bytes: usize,
    ) -> Result<Self, MachineError> {
        let mut machine = Self::new(mode, ram_bytes)?;
        machine.map_device(
            TEXT_CONSOLE_BASE,
            STANDARD_DEVICE_WINDOW_SIZE,
            TextConsole::new(),
        )?;
        machine.map_device(KEYBOARD_BASE, STANDARD_DEVICE_WINDOW_SIZE, Keyboard::new())?;
        machine.map_device(
            SYSTEM_TIMER_BASE,
            STANDARD_DEVICE_WINDOW_SIZE,
            SystemTimer::new(),
        )?;
        Ok(machine)
    }

    /// Copy a program image into RAM starting at physical address zero.
    pub fn load_program(&mut self, image: &[u8]) -> Result<(), MachineError> {
        if image.len() > self.bus.ram().len() {
            return Err(MachineError::ProgramTooLarge {
                image_bytes: image.len(),
                ram_bytes: self.bus.ram().len(),
            });
        }

        self.bus.ram_mut()[..image.len()].copy_from_slice(image);
        Ok(())
    }

    /// Attach a hardware device to a non-overlapping MMIO address range.
    pub fn map_device(
        &mut self,
        base: u64,
        size: u64,
        device: impl BusDevice + 'static,
    ) -> Result<(), MachineError> {
        self.bus.map_device(base, size, device)?;
        Ok(())
    }

    /// Execute one instruction using the complete machine address space.
    pub fn step(&mut self) -> Result<StepOutcome, MachineError> {
        let was_halted = self.cpu.is_halted();
        let outcome = self.cpu.step_on_bus(&mut self.bus)?;
        if !was_halted {
            self.bus.tick_devices();
        }
        Ok(outcome)
    }

    /// Run until HALT or until max_steps have been executed.
    pub fn run_until_halt(&mut self, max_steps: usize) -> Result<RunOutcome, MachineError> {
        if self.cpu.is_halted() {
            return Ok(RunOutcome::Halted { steps: 0 });
        }

        for steps in 0..max_steps {
            if self.step()? == StepOutcome::Halted {
                return Ok(RunOutcome::Halted { steps: steps + 1 });
            }
        }

        Ok(RunOutcome::StepLimitReached { steps: max_steps })
    }

    /// Borrow a mapped device using its base address and concrete Rust type.
    #[must_use]
    pub fn device<T: Any>(&self, base: u64) -> Option<&T> {
        self.bus.device(base)
    }

    /// Mutably borrow a mapped device using its base address and concrete type.
    #[must_use]
    pub fn device_mut<T: Any>(&mut self, base: u64) -> Option<&mut T> {
        self.bus.device_mut(base)
    }

    #[must_use]
    pub fn console(&self) -> Option<&TextConsole> {
        self.device(TEXT_CONSOLE_BASE)
    }

    #[must_use]
    pub fn console_mut(&mut self) -> Option<&mut TextConsole> {
        self.device_mut(TEXT_CONSOLE_BASE)
    }

    #[must_use]
    pub fn keyboard_mut(&mut self) -> Option<&mut Keyboard> {
        self.device_mut(KEYBOARD_BASE)
    }

    #[must_use]
    pub fn timer(&self) -> Option<&SystemTimer> {
        self.device(SYSTEM_TIMER_BASE)
    }

    #[must_use]
    pub const fn cpu(&self) -> &Cpu {
        &self.cpu
    }

    #[must_use]
    pub fn cpu_mut(&mut self) -> &mut Cpu {
        &mut self.cpu
    }

    #[must_use]
    pub const fn bus(&self) -> &SystemBus {
        &self.bus
    }

    #[must_use]
    pub fn bus_mut(&mut self) -> &mut SystemBus {
        &mut self.bus
    }

    #[must_use]
    pub fn ram(&self) -> &[u8] {
        self.bus.ram()
    }

    #[must_use]
    pub fn ram_mut(&mut self) -> &mut [u8] {
        self.bus.ram_mut()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::devices::{KEYBOARD_BASE, SYSTEM_TIMER_BASE};
    use crate::isa::{encode_halt, encode_i21, encode_memory, encode_rrr, Opcode};

    #[test]
    fn machine_owns_ram_and_runs_a_program_through_the_bus() {
        let program = [
            encode_i21(Opcode::MovI, 1, 20).to_le_bytes(),
            encode_i21(Opcode::MovI, 2, 22).to_le_bytes(),
            encode_rrr(Opcode::Add, 3, 1, 2).to_le_bytes(),
            encode_halt().to_le_bytes(),
        ]
        .concat();

        let mut machine = Machine::new(CpuMode::Bits32, 256).expect("machine allocation");
        machine.load_program(&program).expect("program fits");

        assert_eq!(
            machine.run_until_halt(12),
            Ok(RunOutcome::Halted { steps: 4 })
        );
        assert_eq!(machine.cpu().register(3), Some(42));
        assert_eq!(machine.ram().len(), 256);
        assert_eq!(machine.bus().access_count(), 4);
    }

    #[test]
    fn machine_rejects_programs_larger_than_ram() {
        let mut machine = Machine::new(CpuMode::Bits32, 4).expect("machine allocation");
        assert_eq!(
            machine.load_program(&[0; 8]),
            Err(MachineError::ProgramTooLarge {
                image_bytes: 8,
                ram_bytes: 4,
            })
        );
    }

    #[derive(Default)]
    struct ScratchDevice {
        registers: [u8; 16],
    }

    impl BusDevice for ScratchDevice {
        fn as_any(&self) -> &dyn Any {
            self
        }

        fn as_any_mut(&mut self) -> &mut dyn Any {
            self
        }

        fn read(&mut self, offset: u64, output: &mut [u8]) -> Result<(), u32> {
            let start = usize::try_from(offset).map_err(|_| 1_u32)?;
            let end = start.checked_add(output.len()).ok_or(1_u32)?;
            let source = self.registers.get(start..end).ok_or(2_u32)?;
            output.copy_from_slice(source);
            Ok(())
        }

        fn write(&mut self, offset: u64, input: &[u8]) -> Result<(), u32> {
            let start = usize::try_from(offset).map_err(|_| 1_u32)?;
            let end = start.checked_add(input.len()).ok_or(1_u32)?;
            let destination = self.registers.get_mut(start..end).ok_or(2_u32)?;
            destination.copy_from_slice(input);
            Ok(())
        }
    }

    #[test]
    fn cpu_load_and_store_instructions_reach_mapped_hardware() {
        for mode in [CpuMode::Bits32, CpuMode::Bits64] {
            let program = [
                encode_i21(Opcode::MovI, 1, 0x1000).to_le_bytes(),
                encode_i21(Opcode::MovI, 2, 0x5A).to_le_bytes(),
                encode_memory(Opcode::StoreW, 2, 1, 0).to_le_bytes(),
                encode_memory(Opcode::LoadW, 3, 1, 0).to_le_bytes(),
                encode_halt().to_le_bytes(),
            ]
            .concat();

            let mut machine = Machine::new(mode, 128).expect("machine allocation");
            machine
                .map_device(0x1000, 16, ScratchDevice::default())
                .expect("device mapping");
            machine.load_program(&program).expect("program fits");

            assert_eq!(
                machine.run_until_halt(10),
                Ok(RunOutcome::Halted { steps: 5 })
            );
            assert_eq!(machine.cpu().register(3), Some(0x5A));
            // Five instruction fetches, one device write, and one device read.
            assert_eq!(machine.bus().access_count(), 7);
        }
    }
    #[test]
    fn standard_console_receives_output_from_cpu_store_word() {
        for mode in [CpuMode::Bits32, CpuMode::Bits64] {
            let program = [
                encode_i21(Opcode::MovHi, 1, 0xFFFF).to_le_bytes(),
                encode_i21(Opcode::MovI, 2, b'A' as i32).to_le_bytes(),
                encode_memory(Opcode::StoreW, 2, 1, 0).to_le_bytes(),
                encode_halt().to_le_bytes(),
            ]
            .concat();

            let mut machine = Machine::new_with_standard_devices(mode, 128).expect("machine setup");
            machine.load_program(&program).expect("program fits");

            assert_eq!(
                machine.run_until_halt(10),
                Ok(RunOutcome::Halted { steps: 4 })
            );
            assert_eq!(machine.console().unwrap().output(), b"A");
            assert_eq!(machine.timer().unwrap().ticks(), 4);
        }
    }

    #[test]
    fn keyboard_input_is_read_by_the_cpu_through_the_bus() {
        let program = [
            encode_i21(Opcode::MovHi, 1, 0xFFFF).to_le_bytes(),
            encode_i21(Opcode::MovI, 2, 0x1000).to_le_bytes(),
            encode_rrr(Opcode::Add, 1, 1, 2).to_le_bytes(),
            encode_memory(Opcode::LoadW, 3, 1, 0).to_le_bytes(),
            encode_halt().to_le_bytes(),
        ]
        .concat();

        let mut machine =
            Machine::new_with_standard_devices(CpuMode::Bits32, 128).expect("machine setup");
        machine.keyboard_mut().unwrap().push_bytes(b"K");
        machine.load_program(&program).expect("program fits");

        assert_eq!(
            machine.run_until_halt(10),
            Ok(RunOutcome::Halted { steps: 5 })
        );
        assert_eq!(machine.cpu().register(3), Some(b'K' as u64));
        assert_eq!(machine.keyboard_mut().unwrap().queued_bytes(), 0);
    }

    #[test]
    fn timer_counts_completed_instructions_deterministically() {
        let program = [
            encode_i21(Opcode::MovHi, 1, 0xFFFF).to_le_bytes(),
            encode_i21(Opcode::MovI, 2, 0x2000).to_le_bytes(),
            encode_rrr(Opcode::Add, 1, 1, 2).to_le_bytes(),
            encode_memory(Opcode::LoadW, 3, 1, 0).to_le_bytes(),
            encode_halt().to_le_bytes(),
        ]
        .concat();

        let mut machine =
            Machine::new_with_standard_devices(CpuMode::Bits64, 128).expect("machine setup");
        machine.load_program(&program).expect("program fits");

        assert_eq!(
            machine.run_until_halt(10),
            Ok(RunOutcome::Halted { steps: 5 })
        );
        assert_eq!(machine.cpu().register(3), Some(3));
        assert_eq!(machine.timer().unwrap().ticks(), 5);
        assert_eq!(
            machine
                .device::<SystemTimer>(SYSTEM_TIMER_BASE)
                .unwrap()
                .ticks(),
            5
        );
        assert_eq!(
            machine
                .device::<Keyboard>(KEYBOARD_BASE)
                .unwrap()
                .queued_bytes(),
            0
        );
    }
}
