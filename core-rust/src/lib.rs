//! The original X8A7-6432 machine core.
//!
//! This crate is deliberately independent of the browser interface. The same
//! CPU implementation can be tested natively and compiled to WebAssembly.

pub mod bus;
pub mod cpu;
pub mod isa;
pub mod machine;

pub use bus::{Bus, BusAccess, BusAccessKind, BusDevice, BusError, RamBus, SystemBus};
pub use cpu::{Cpu, CpuError, CpuFlags, CpuMode, RunOutcome, StepOutcome};
pub use machine::{Machine, MachineError};
