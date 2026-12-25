# X8A7-6432 PC Emulator

**REDESIGNING SOFTWARE HURDLES FOR US ALL**

An original browser-based computer emulator project. The goal is to build a custom X8A7 CPU architecture and virtual hardware without relying on a prebuilt emulation engine.

## Current status

The X8A7 foundation now includes:

- A draft X8A7-32 and X8A7-64 CPU interpreter written in Rust
- 32 integer registers, with r0 hardwired to zero
- A byte-addressed program counter and fixed 32-bit instruction words
- Arithmetic, logic, load/store, branch, MOVHI, NOP, and HALT instructions
- Native-width arithmetic and memory operations
- Zero, negative, carry, and overflow flags
- A machine wrapper that owns virtual RAM
- A system bus shared by instruction fetches and data accesses
- Memory-mapped device support and bus access diagnostics
- A text console that receives guest CPU STOREW output
- A keyboard input queue that guest programs can read
- A deterministic system timer advanced by completed CPU instructions
- Typed host-side device inspection and input methods
- A browser-facing WebAssembly API for booting, stepping, and reading the Rust machine\n- A guest bring-up program that writes through the virtual text-console MMIO device\n- Automated unit tests and a GitHub Actions build for native Rust and WebAssembly

The ISA and physical memory map are both **Draft 0.1**. They are working designs and may change as the hardware is specified.

The browser Power on button now loads the Rust machine core from `x8a7_core.wasm`, starts an X8A7-32 or X8A7-64 machine, and executes a real guest program that writes to the virtual text console. The current bring-up machine uses 2 MiB of RAM and halts after printing its test message; the RAM slider is still a setup control and is not yet connected to machine allocation. This is not an operating-system boot yet.

## Project structure

- `index.html` — browser interface and first power-on demonstration
- `core/boot.c` — source for the initial WebAssembly message demonstration
- `core/boot-wasm.js` — generated WebAssembly for that demonstration
- `scripts/build-wasm.sh` — rebuilds the initial C WebAssembly component
- `core-rust/` — original X8A7 CPU, machine, address bus, RAM, and standard devices
- `core-rust/src/devices/` — text console, keyboard, and system timer
- `docs/X8A7-ISA-v0.1.md` — draft instruction set
- `docs/X8A7-MEMORY-MAP-v0.1.md` — draft physical address space and device register layouts
- `.github/workflows/rust-core.yml` — automated Rust and WebAssembly checks

## Standard device addresses

| Device | Base address |
|---|---:|
| Text console | `0xFFFF0000` |
| Keyboard | `0xFFFF1000` |
| System timer | `0xFFFF2000` |

These are provisional Draft 0.1 addresses.

## Test the Rust machine

Install Rust, then run:

```sh
cargo test --manifest-path core-rust/Cargo.toml
```

Check formatting:

```sh
cargo fmt --manifest-path core-rust/Cargo.toml -- --check
```

Check the WebAssembly build:

```sh
rustup target add wasm32-unknown-unknown
cargo build --manifest-path core-rust/Cargo.toml --release --target wasm32-unknown-unknown
```

## Run the browser demonstration

Build the Rust WebAssembly target with the GitHub Actions workflow, download its `x8a7-core-wasm` artifact, and place `x8a7_core.wasm` beside `index.html`. Serve the project over HTTP (for example, GitHub Pages or a local web server), then open the page. The browser fetches and executes the actual Rust machine module.

## Next construction stages

1. Connect the Rust machine core to the browser through a small WebAssembly interface.
2. Add a graphical display device and a browser keyboard-event bridge.
3. Implement a virtual HDD controller, persistent disk image, and HDD activity reporting.
4. Add reset/exception behavior and refine the device map.
5. Add the practical 3D hardware viewer and HDD activity camera.
6. Develop ARM and x86 compatibility modes as separate CPU interpreters.

## Project identity

- Project: X8A7-6432
- Repository: X8A7-6432-pc-emu
- Platform: Browser
- Interface: HTML, CSS, and TypeScript/JavaScript
- Machine core: Rust, compiled for native tests and WebAssembly
