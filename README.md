# X8A7-6432 PC Emulator

**REDESIGNING SOFTWARE HURDLES FOR US ALL**

An original browser-based computer emulator project. The long-term goal is to create a custom X8A7 CPU architecture and virtual hardware in JavaScript, without relying on a prebuilt emulation engine.

## Current status

The repository currently contains the first interface prototype:

- X8A7-32 and X8A7-64 native architecture choices
- ARM and x86 compatibility choices (planned; not implemented yet)
- Adjustable virtual RAM setting
- A persistent achievement for allocating more than 1 GB of virtual RAM
- Basic power-on and reset interface

**Important:** The current power-on screen is a UI prototype. It does not yet execute X8A7 machine instructions or boot an operating system.

## Planned development

1. Build the X8A7 virtual CPU and instruction interpreter.
2. Connect virtual RAM to the CPU.
3. Design the virtual motherboard and 3D hardware viewer.
4. Implement the virtual HDD, disk activity camera, and persistent virtual disk.
5. Add optional random hardware events and thermal simulation.
6. Develop compatibility modes as separate CPU interpreters.

## Run it

Open `index.html` in a modern web browser. No build tools or installation are required for this prototype.

## Project identity

- Project: X8A7-6432
- Repository: X8A7-6432-pc-emu
- Platform: Browser
- Initial implementation: HTML, CSS, and JavaScript
