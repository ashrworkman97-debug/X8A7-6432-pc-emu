//! Deterministic system timer driven by completed CPU instructions.

use crate::bus::BusDevice;
use core::any::Any;

/// A simple free-running counter.
///
/// Reading offset 0x00 returns the low 32 or 64 bits of the instruction count,
/// according to the CPU's native LOADW width. The counter advances once after
/// every successfully completed CPU instruction, including HALT. It does not
/// claim to represent wall-clock time.
#[derive(Debug, Default)]
pub struct SystemTimer {
    ticks: u64,
}

impl SystemTimer {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub const fn ticks(&self) -> u64 {
        self.ticks
    }
}

impl BusDevice for SystemTimer {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    fn read(&mut self, offset: u64, output: &mut [u8]) -> Result<(), u32> {
        if offset != 0 || output.len() > 8 {
            return Err(1);
        }

        output.copy_from_slice(&self.ticks.to_le_bytes()[..output.len()]);
        Ok(())
    }

    fn write(&mut self, _offset: u64, _input: &[u8]) -> Result<(), u32> {
        Err(2)
    }

    fn tick(&mut self) {
        self.ticks = self.ticks.wrapping_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timer_exposes_a_little_endian_instruction_count() {
        let mut timer = SystemTimer::new();
        timer.tick();
        timer.tick();
        timer.tick();

        let mut count = [0; 4];
        timer.read(0, &mut count).unwrap();
        assert_eq!(u32::from_le_bytes(count), 3);
    }
}
