//! The first owning machine wrapper: a CPU paired with virtual RAM.

use crate::{Cpu, CpuError, CpuMode, RunOutcome, StepOutcome};
use core::fmt;

/// Errors returned while creating or operating a virtual X8A7 machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MachineError {
    RamAllocationFailed {
        requested_bytes: usize,
    },
    ProgramTooLarge {
        image_bytes: usize,
        ram_bytes: usize,
    },
    Cpu(CpuError),
}

impl fmt::Display for MachineError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RamAllocationFailed { requested_bytes } => {
                write!(formatter, "could not allocate {requested_bytes} bytes of virtual RAM")
            }
            Self::ProgramTooLarge { image_bytes, ram_bytes } => write!(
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
            Self::Cpu(error) => Some(error),
            _ => None,
        }
    }
}

impl From<CpuError> for MachineError {
    fn from(error: CpuError) -> Self {
        Self::Cpu(error)
    }
}

/// A minimal computer: one X8A7 CPU and a contiguous block of virtual RAM.
pub struct Machine {
    cpu: Cpu,
    ram: Vec<u8>,
}

impl Machine {
    /// Create a machine with the requested native CPU mode and RAM size.
    pub fn new(mode: CpuMode, ram_bytes: usize) -> Result<Self, MachineError> {
        let mut ram = Vec::new();
        ram.try_reserve_exact(ram_bytes)
            .map_err(|_| MachineError::RamAllocationFailed {
                requested_bytes: ram_bytes,
            })?;
        ram.resize(ram_bytes, 0);

        Ok(Self {
            cpu: Cpu::new(mode),
            ram,
        })
    }

    /// Copy a program image to RAM starting at address zero.
    pub fn load_program(&mut self, image: &[u8]) -> Result<(), MachineError> {
        if image.len() > self.ram.len() {
            return Err(MachineError::ProgramTooLarge {
                image_bytes: image.len(),
                ram_bytes: self.ram.len(),
            });
        }

        self.ram[..image.len()].copy_from_slice(image);
        Ok(())
    }

    pub fn step(&mut self) -> Result<StepOutcome, MachineError> {
        Ok(self.cpu.step(&mut self.ram)?)
    }

    pub fn run_until_halt(&mut self, max_steps: usize) -> Result<RunOutcome, MachineError> {
        Ok(self.cpu.run_until_halt(&mut self.ram, max_steps)?)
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
    pub fn ram(&self) -> &[u8] {
        &self.ram
    }

    #[must_use]
    pub fn ram_mut(&mut self) -> &mut [u8] {
        &mut self.ram
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::isa::{encode_halt, encode_i21, encode_rrr, Opcode};

    #[test]
    fn machine_owns_ram_and_runs_a_program() {
        let program = [
            encode_i21(Opcode::MovI, 1, 20).to_le_bytes(),
            encode_i21(Opcode::MovI, 2, 22).to_le_bytes(),
            encode_rrr(Opcode::Add, 3, 1, 2).to_le_bytes(),
            encode_halt().to_le_bytes(),
        ]
        .concat();

        let mut machine = Machine::new(CpuMode::Bits32, 256).expect("RAM allocation");
        machine.load_program(&program).expect("program fits");

        assert_eq!(
            machine.run_until_halt(12),
            Ok(RunOutcome::Halted { steps: 4 })
        );
        assert_eq!(machine.cpu().register(3), Some(42));
        assert_eq!(machine.ram().len(), 256);
    }

    #[test]
    fn machine_rejects_programs_larger_than_ram() {
        let mut machine = Machine::new(CpuMode::Bits32, 4).expect("RAM allocation");
        assert_eq!(
            machine.load_program(&[0; 8]),
            Err(MachineError::ProgramTooLarge {
                image_bytes: 8,
                ram_bytes: 4,
            })
        );
    }
}
