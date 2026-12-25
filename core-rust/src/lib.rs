//! The original X8A7-6432 machine core.
//!
//! This crate is deliberately independent of the browser interface. The same
//! CPU implementation can be tested natively and compiled to WebAssembly.

pub mod bus;
pub mod cpu;
pub mod devices;
pub mod isa;
pub mod machine;

#[cfg(target_arch = "wasm32")]
mod wasm_api;

pub use bus::{Bus, BusAccess, BusAccessKind, BusDevice, BusError, RamBus, SystemBus};
pub use cpu::{Cpu, CpuError, CpuFlags, CpuMode, RunOutcome, StepOutcome};
pub use devices::{
    Keyboard, SystemTimer, TextConsole, KEYBOARD_BASE, STANDARD_DEVICE_WINDOW_SIZE,
    SYSTEM_TIMER_BASE, TEXT_CONSOLE_BASE,
};
pub use machine::{Machine, MachineError};
