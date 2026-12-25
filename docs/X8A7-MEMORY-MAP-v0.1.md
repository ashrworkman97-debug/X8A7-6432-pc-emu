# X8A7 Physical Address Space — Draft 0.1

**Status:** Working draft for the first system bus implementation.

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

## Device mapping

The device map is currently configured by the machine implementation rather than fixed permanently in the ISA. This keeps the early hardware layout flexible while the device list is being designed.

The automated tests use `0xFFFF0000` as an example device address. This is a test mapping, not yet a permanent address assignment for a production device.

A device implements two operations:

- Read bytes from a device-relative offset.
- Write bytes to a device-relative offset.

A device can use those operations to expose registers, buffers, status bits, or other hardware behavior. Device-specific failures are returned to the bus and then surfaced as CPU faults.

## Access behavior

For each successful bus access, the bus records:

- Monotonically increasing access sequence number.
- Read or write direction.
- Physical byte address.
- Access width in bytes.

Instruction fetches are bus reads too. This basic activity record will later give the HDD CAM and hardware diagnostics a reliable event stream instead of invented animation.

## Current limits

The current bus implementation provides RAM and an MMIO device interface, but no real HDD, display, keyboard, timer, interrupt controller, DMA controller, or PCI-style discovery has been implemented yet. Device addresses and register layouts remain provisional until those devices are designed.
