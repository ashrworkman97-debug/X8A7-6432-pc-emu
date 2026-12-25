//! Simple memory-mapped text output console.

use crate::bus::BusDevice;
use core::any::Any;

/// A byte-oriented text console attached to the X8A7 system bus.
///
/// Register layout:
///
/// - Offset 0x00: TX data. Writes append bytes to the console output.
/// - Offset 0x04: status. Reads return 1 (ready).
///
/// Each native STOREW can send several little-endian bytes. Trailing zero
/// padding in a word write is ignored so a small integer can print one or more
/// ASCII characters without adding NUL characters to the output.
#[derive(Debug, Default)]
pub struct TextConsole {
    output: Vec<u8>,
    write_count: u64,
}

impl TextConsole {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// All bytes written to the TX data register so far.
    #[must_use]
    pub fn output(&self) -> &[u8] {
        &self.output
    }

    /// Console output interpreted as UTF-8, replacing invalid bytes safely.
    #[must_use]
    pub fn output_text(&self) -> String {
        String::from_utf8_lossy(&self.output).into_owned()
    }

    #[must_use]
    pub const fn write_count(&self) -> u64 {
        self.write_count
    }

    pub fn clear(&mut self) {
        self.output.clear();
        self.write_count = 0;
    }
}

impl BusDevice for TextConsole {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    fn read(&mut self, offset: u64, output: &mut [u8]) -> Result<(), u32> {
        match offset {
            0x04 => {
                output.fill(0);
                if let Some(first) = output.first_mut() {
                    *first = 1;
                }
                Ok(())
            }
            _ => Err(1),
        }
    }

    fn write(&mut self, offset: u64, input: &[u8]) -> Result<(), u32> {
        if offset != 0x00 {
            return Err(2);
        }

        let meaningful_length = input
            .iter()
            .rposition(|byte| *byte != 0)
            .map_or(0, |index| index + 1);

        if meaningful_length > 0 {
            self.output.extend_from_slice(&input[..meaningful_length]);
            self.write_count = self.write_count.wrapping_add(1);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn console_accepts_text_and_ignores_store_word_padding() {
        let mut console = TextConsole::new();
        console
            .write(0, &[b'X', b'8', b'A', b'7', 0, 0, 0, 0])
            .unwrap();
        assert_eq!(console.output(), b"X8A7");
        assert_eq!(console.output_text(), "X8A7");
        assert_eq!(console.write_count(), 1);
    }

    #[test]
    fn console_status_register_reports_ready() {
        let mut console = TextConsole::new();
        let mut status = [0; 4];
        console.read(4, &mut status).unwrap();
        assert_eq!(status, [1, 0, 0, 0]);
    }
}
