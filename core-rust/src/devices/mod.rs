//! First standard X8A7 motherboard devices.

mod console;
mod keyboard;
mod timer;

pub use console::TextConsole;
pub use keyboard::Keyboard;
pub use timer::SystemTimer;

/// Text console transmit/status registers.
pub const TEXT_CONSOLE_BASE: u64 = 0xFFFF_0000;
/// Keyboard data/status registers.
pub const KEYBOARD_BASE: u64 = 0xFFFF_1000;
/// Read-only instruction counter timer.
pub const SYSTEM_TIMER_BASE: u64 = 0xFFFF_2000;
/// Reserved address window for each initial device.
pub const STANDARD_DEVICE_WINDOW_SIZE: u64 = 0x100;
