# X8A7-6432 PC Emulator

**REDESIGNING SOFTWARE HURDLES FOR US ALL**

An original browser-based computer emulator project. The long-term goal is to create a custom X8A7 CPU architecture and virtual hardware without relying on a prebuilt emulation engine.

## Current status

The first power-on test now executes a small compiled WebAssembly component:

- The Power on button instantiates the WebAssembly module.
- The module calls the browser's `print_line` host function.
- The message is written into the output area as text returned from WebAssembly, not as HTML markup.
- Reset returns the interface to the powered-off state.
- X8A7-32 and X8A7-64 native architecture choices
- ARM and x86 compatibility choices (planned; not implemented yet)
- Adjustable virtual RAM setting
- A persistent achievement for allocating more than 1 GB of configured virtual RAM

The boot-message component is written in C and compiled to WebAssembly. It is only a first runtime demonstration: **the custom X8A7 CPU, instruction interpreter, real virtual RAM, disk controller, and operating system boot process do not exist yet.** The message is not an operating system boot log.

## Project structure

- `index.html` — browser interface and power/reset controls
- `core/boot.c` — source for the first WebAssembly power-on component
- `core/boot-wasm.js` — generated WebAssembly bytes, loaded by the browser
- `scripts/build-wasm.sh` — rebuilds the WebAssembly component with Clang

## Rebuild the WebAssembly component

A Clang installation with the WebAssembly 32-bit target and `wasm-ld` is required.

From the repository root, run:

```sh
sh scripts/build-wasm.sh
```

This regenerates `core/boot-wasm.js` from `core/boot.c`.

## Run it

Open `index.html` in a modern browser. The generated WebAssembly module is included through a local JavaScript file, so a separate server is not required for this initial test.

## Planned development

1. Define the X8A7 instruction set and CPU registers.
2. Build the native X8A7-32 and X8A7-64 CPU interpreters, with Rust/WebAssembly considered for the core.
3. Connect CPU execution to virtual RAM and virtual devices.
4. Design the virtual motherboard and 3D hardware viewer.
5. Implement the virtual HDD, disk activity camera, and persistent virtual disk.
6. Add optional random hardware events and thermal simulation.
7. Develop ARM and x86 compatibility modes as separate CPU interpreters.

## Project identity

- Project: X8A7-6432
- Repository: X8A7-6432-pc-emu
- Platform: Browser
- Interface: HTML, CSS, and JavaScript
- First compiled runtime component: C to WebAssembly
