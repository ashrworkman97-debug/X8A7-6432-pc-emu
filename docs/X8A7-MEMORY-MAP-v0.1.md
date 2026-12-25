# X8A7 Physical Address Space — Draft 0.1

**Status:** Working draft for the first system bus and standard devices.

## Addressing model

X8A7 uses byte-addressed physical memory. Address zero is the beginning of installed virtual RAM.

- RAM occupies the range `0x00000000` through `RAM_SIZE - 1`.
- RAM is zero-filled when the virtual machine is created.
- The CPU fetches instructions and performs data loads/stores through the same system bus.
- Memory-mapped devices are attached by registering a base address and a size with the machine.
- A device receives offsets relative to its own mapped base address.
- Device mappings cannot overlap RAM or another registered device.
- A bus transaction must fit entirely inside one mapping. A transaction that crosses a region boundary is unmapped and faults; the bus does not silently split it.
- Unmapped addresses produce a bus fault.
- Successful reads and writes are counted and the latest access is recorded for diagnostics and future hardware activity visualization.

## Initial standard device map

The first standard motherboard devices are mapped into fixed high-address windows. These addresses are now reserved for the initial virtual hardware.

| Device | Base address | Window | Purpose |
|---|---:|---:|---|
| Text console | `0xFFFF0000` | `0x100` bytes | CPU text output and ready status |
| Keyboard | `0xFFFF1000` | `0x100` bytes | Host-fed input queue and input status |
| System timer | `0xFFFF2000` | `0x100` bytes | Deterministic instruction counter |

Machines created with `Machine::new_with_standard_devices` receive these three devices. A bare `Machine::new` contains RAM only and can be configured with custom mappings.

The addresses and layouts are Draft 0.1 and can be revised as the architecture grows.

## Text console registers

- Offset `0x00`: TX data. A CPU write appends bytes to the console output.
- Offset `0x04`: status. A read returns 1 in bit 0 to indicate that the console is ready.
- Console output is available to the host as bytes and as lossily decoded UTF-8.
- Native `STOREW` writes use little-endian byte order. Trailing zero padding in each word write is ignored.

## Keyboard registers

- Offset `0x00`: DATA. A read consumes up to the requested number of queued bytes. Empty positions are returned as zero.
- Offset `0x04`: STATUS. Bit 0 is set when at least one byte is waiting.
- The host can feed bytes into the queue. Browser keyboard-event translation is not connected yet.
- The keyboard is read-only from the guest CPU's perspective.

## System timer

- Offset `0x00`: a little-endian 64-bit instruction counter. A 32-bit CPU reads its low 32 bits with LOADW.
- The counter increments once after each successfully completed CPU instruction, including HALT.
- The timer is deterministic and instruction-driven; it is not a wall-clock timer.
- Guest writes to the timer are rejected.

## Device implementation interface

A device implements read and write operations for its assigned MMIO range. The system bus passes device-relative offsets to those operations and converts device errors into bus faults.

Mapped devices can also expose typed host-side inspection handles, allowing tests and future browser integration to inspect console output, feed keyboard input, and read timer state without bypassing guest bus transactions.

## Access behavior

For each successful bus access, the bus records:

- Monotonically increasing access sequence number.
- Read or write direction.
- Physical byte address.
- Access width in bytes.

Instruction fetches are bus reads too. The system timer advances once per completed CPU instruction through the machine execution path.

## Current limits

The standard text console, keyboard queue, and deterministic system timer are implemented and tested. A graphical display, browser keyboard-event bridge, HDD controller, interrupt controller, DMA controller, and PCI-style device discovery have not been implemented yet.
