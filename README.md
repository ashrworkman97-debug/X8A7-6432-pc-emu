# X8A7-6432 PC Emulator

**REDESIGNING SOFTWARE HURDLES FOR US ALL**

An original browser-based computer emulator project. The goal is to build a custom X8A7 CPU architecture and virtual hardware without relying on a prebuilt emulation engine.

## Current status

The X8A7 foundation now includes:

- A draft X8A7-32 and X8A7-64 CPU interpreter written in Rust
- 32 integer registers, with r0 hardwired to zero
- A byte-addressed program counter and fixed 32-bit instruction words
- Arithmetic, logic, load/store, branch, NOP, and HALT instructions
- Native-width arithmetic and memory operations
- Zero, negative, carry, and overflow flags
- A machine wrapper that owns virtual RAM
- A system bus shared by instruction fetches and data accesses
- A memory-mapped device interface for future virtual hardware
- Bus access diagnostics recording sequence, read/write direction, address, and width
- Automated unit tests and a GitHub Actions build for native Rust and WebAssembly

The ISA and physical memory map are both **Draft 0.1**. They are working designs and may change as the hardware is specified.

The browser Power on button still runs the earlier small C-to-WebAssembly message demonstration. The new Rust CPU, RAM, and bus are not connected to the browser interface yet. The project does not boot an operating system.

## Project structure

- `index.html` — browser interface and first power-on demonstration
- `core/boot.c` — source for the initial WebAssembly message demonstration
- `core/boot-wasm.js` — generated WebAssembly for that demonstration
- `scripts/build-wasm.sh` — rebuilds the initial C WebAssembly component
- `core-rust/` — original X8A7 CPU, RAM-owning machine, and bus implementation
- `docs/X8A7-ISA-v0.1.md` — draft instruction set
- `docs/X8A7-MEMORY-MAP-v0.1.md` — draft physical address-space and bus rules
- `.github/workflows/rust-core.yml` — automated Rust and WebAssembly checks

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

Open `index.html` in a modern browser. The generated WebAssembly message component is included locally, so a separate server is not required for this initial demonstration.

## Next construction stages

1. Refine the draft X8A7 instruction set and physical address map.
2. Connect the Rust machine core to the browser through a small WebAssembly interface.
3. Add a reset model, exceptions, and a proper memory map for selected devices.
4. Implement the virtual display, keyboard, timer, and HDD controllers.
5. Add the practical 3D hardware viewer and HDD activity camera.
6. Develop ARM and x86 compatibility modes as separate CPU interpreters.

## Project identity

- Project: X8A7-6432
- Repository: X8A7-6432-pc-emu
- Platform: Browser
- Interface: HTML, CSS, and TypeScript/JavaScript
- Machine core: Rust, compiled for native tests and WebAssembly
