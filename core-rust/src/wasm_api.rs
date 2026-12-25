//! Small browser-facing interface for the real X8A7 machine.
use crate::isa::{encode_halt, encode_i21, encode_memory, Opcode};
use crate::{CpuMode, Machine, StepOutcome, TEXT_CONSOLE_BASE};
use std::cell::RefCell;

const BRINGUP_RAM_BYTES: usize = 2 * 1024 * 1024;
thread_local! {
    static MACHINE: RefCell<Option<Machine>> = const { RefCell::new(None) };
}

/// Start a fresh 32-bit or 64-bit X8A7 machine. Returns zero on success.
#[no_mangle]
pub extern "C" fn x8a7_boot(mode: u32) -> i32 {
    let cpu_mode = match mode {
        32 => CpuMode::Bits32,
        64 => CpuMode::Bits64,
        _ => return -1,
    };
    let mut machine = match Machine::new_with_standard_devices(cpu_mode, BRINGUP_RAM_BYTES) {
        Ok(machine) => machine,
        Err(_) => return -2,
    };
    let mut words = vec![encode_i21(
        Opcode::MovHi,
        1,
        (TEXT_CONSOLE_BASE >> 16) as i32,
    )];
    for byte in b"X8A7 Rust machine online.\n" {
        words.push(encode_i21(Opcode::MovI, 2, i32::from(*byte)));
        words.push(encode_memory(Opcode::StoreW, 2, 1, 0));
    }
    words.push(encode_halt());
    let image: Vec<u8> = words.into_iter().flat_map(u32::to_le_bytes).collect();
    if machine.load_program(&image).is_err() {
        return -3;
    }
    MACHINE.with(|slot| *slot.borrow_mut() = Some(machine));
    0
}

/// Execute one guest instruction: zero=executed, one=halted, negative=error.
#[no_mangle]
pub extern "C" fn x8a7_step() -> i32 {
    MACHINE.with(|slot| {
        let mut slot = slot.borrow_mut();
        let Some(machine) = slot.as_mut() else {
            return -4;
        };
        match machine.step() {
            Ok(StepOutcome::Executed) => 0,
            Ok(StepOutcome::Halted) => 1,
            Err(_) => -5,
        }
    })
}

#[no_mangle]
pub extern "C" fn x8a7_console_len() -> u32 {
    MACHINE.with(|slot| {
        slot.borrow()
            .as_ref()
            .and_then(Machine::console)
            .map_or(0, |console| {
                console.output().len().min(u32::MAX as usize) as u32
            })
    })
}

#[no_mangle]
pub extern "C" fn x8a7_console_byte(index: u32) -> u32 {
    MACHINE.with(|slot| {
        slot.borrow()
            .as_ref()
            .and_then(Machine::console)
            .and_then(|console| console.output().get(index as usize))
            .copied()
            .map_or(0, u32::from)
    })
}

/// Queue one byte for the guest keyboard.
#[no_mangle]
pub extern "C" fn x8a7_key_down(byte: u32) -> i32 {
    if byte > u8::MAX as u32 {
        return -1;
    }
    MACHINE.with(|slot| {
        let mut slot = slot.borrow_mut();
        let Some(machine) = slot.as_mut() else {
            return -4;
        };
        machine.keyboard_mut().map_or(-6, |keyboard| {
            keyboard.push_key(byte as u8);
            0
        })
    })
}

#[no_mangle]
pub extern "C" fn x8a7_is_halted() -> i32 {
    MACHINE.with(|slot| {
        if slot
            .borrow()
            .as_ref()
            .is_some_and(|machine| machine.cpu().is_halted())
        {
            1
        } else {
            0
        }
    })
}
