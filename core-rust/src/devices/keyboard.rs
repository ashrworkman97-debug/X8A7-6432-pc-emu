//! Host-fed, memory-mapped keyboard input queue.

use crate::bus::BusDevice;
use core::any::Any;
use std::collections::VecDeque;

/// Keyboard register layout:
///
/// - Offset 0x00: DATA. Reading consumes up to the requested number of bytes.
/// - Offset 0x04: STATUS. Bit 0 is set when at least one byte is waiting.
///
/// The host interface feeds ASCII/UTF-8 bytes into the queue. A later input
/// layer can translate browser key events into these bytes.
#[derive(Debug, Default)]
pub struct Keyboard {
    queue: VecDeque<u8>,
}

impl Keyboard {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push_key(&mut self, byte: u8) {
        self.queue.push_back(byte);
    }

    pub fn push_bytes(&mut self, bytes: &[u8]) {
        self.queue.extend(bytes.iter().copied());
    }

    #[must_use]
    pub fn queued_bytes(&self) -> usize {
        self.queue.len()
    }
}

impl BusDevice for Keyboard {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    fn read(&mut self, offset: u64, output: &mut [u8]) -> Result<(), u32> {
        match offset {
            0x00 => {
                for byte in output {
                    *byte = self.queue.pop_front().unwrap_or(0);
                }
                Ok(())
            }
            0x04 => {
                output.fill(0);
                if let Some(first) = output.first_mut() {
                    *first = u8::from(!self.queue.is_empty());
                }
                Ok(())
            }
            _ => Err(1),
        }
    }

    fn write(&mut self, _offset: u64, _input: &[u8]) -> Result<(), u32> {
        Err(2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyboard_data_register_consumes_queued_bytes() {
        let mut keyboard = Keyboard::new();
        keyboard.push_bytes(b"Hi");

        let mut data = [0; 4];
        keyboard.read(0, &mut data).unwrap();

        assert_eq!(&data, b"Hi\0\0");
        assert_eq!(keyboard.queued_bytes(), 0);
    }

    #[test]
    fn keyboard_status_reports_waiting_input() {
        let mut keyboard = Keyboard::new();
        keyboard.push_key(b'Q');

        let mut status = [0];
        keyboard.read(4, &mut status).unwrap();
        assert_eq!(status, [1]);

        let mut data = [0];
        keyboard.read(0, &mut data).unwrap();

        keyboard.read(4, &mut status).unwrap();
        assert_eq!(status, [0]);
    }
}
