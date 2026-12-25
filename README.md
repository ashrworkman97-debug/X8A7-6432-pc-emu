# X8A7-6432 PC Emulator

**REDESIGNING SOFTWARE HURDLES FOR US ALL**

An original browser-based computer emulator project. The long-term goal is to create a custom X8A7 CPU architecture and virtual hardware without relying on a prebuilt emulation engine.

## Current status

The repository now has the first draft of the actual X8A7 machine foundation:

- A Rust CPU interpreter for the draft X8A7-32 and X8A7-64 instruction sets
- 32 integer registers, with r0 hardwired to zero
- A byte-addressed program counter and 32-bit instruction words
- Arithmetic, logic, load/store, branch, NOP, and HALT instructions
- Native-width arithmetic and memory operations
- Zero, negative, carry, and overflow flags
- A machine wrapper that owns virtual RAM and loads program images
- Unit tests for arithmetic, branching, registers, memory, and bounds checking
- A GitHub Actions workflow to test the Rust core and check its WebAssembly build

The ISA is documented as **Draft 0.1**. It is a starting point, not a frozen architecture standard.

The browser Power on button still runs the earlier small C-to-WebAssembly message demonstration. The new Rust CPU and machine core are not connected to the browser interface yet. The project does not boot an operating system.

## Project structure

- `index.html` — browser interface and first power-on demonstration
- `core/boot.c` — source for the initial WebAssembly message demonstration
- `core/boot-wasm.js` — generated WebAssembly for that demonstration
- `scripts/build-wasm.sh` — rebuilds the initial C WebAssembly component
- `core-rust/` — original X8A7 CPU and machine implementation in Rust
- `docs/X8A7-ISA-v0.1.md` — draft instruction set and machine model
- `.github/workflows/rust-core.yml` — automated Rust and WebAssembly checks

## Test the Rust machine core

Install Rust, then run:

```sh
cargo test --manifest-path core-rust/Cargo.toml
```

Check that the core can compile to WebAssembly:

```sh
rustup target add wasm32-unknown-unknown
cargo build --manifest-path core-rust/Cargo.toml --release --target wasm32-unknown-unknown
```

## Run the browser demonstration

Open `index.html` in a modern browser. The generated WebAssembly message component is included locally, so a separate server is not required for this initial demonstration.

## Planned development

1. Review and refine the draft X8A7 instruction set.
2. Connect the Rust machine core to the browser through a small WebAssembly interface.
3. Add a proper memory map and CPU reset/exception behavior.
4. Design the virtual motherboard and practical 3D hardware viewer.
5. Implement the virtual HDD, disk activity camera, and persistent virtual disk.
6. Add optional random hardware events and thermal simulation.
7. Develop ARM and x86 compatibility modes as separate CPU interpreters.

## Project identity

- Project: X8A7-6432
- Repository: X8A7-6432-pc-emu
- Platform: Browser
- Interface: HTML, CSS, and TypeScript/JavaScript
- Machine core: Rust, compiled for native tests and WebAssembly
