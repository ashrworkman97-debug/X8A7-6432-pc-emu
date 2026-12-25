//! The X8A7 system: CPU, address bus, RAM, and mapped hardware devices.

use crate::bus::{BusDevice, BusError, SystemBus};
use crate::{Cpu, CpuError, CpuMode, RunOutcome, StepOutcome};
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
        Ok(self.cpu.step_on_bus(&mut self.bus)?)
    }

    /// Run until HALT or until max_steps have been executed.
    pub fn run_until_halt(&mut self, max_steps: usize) -> Result<RunOutcome, MachineError> {
        Ok(self.cpu.run_on_bus(&mut self.bus, max_steps)?)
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
    use crate::bus::Bus;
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
}
