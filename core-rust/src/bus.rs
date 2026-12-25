//! Address bus for the X8A7 machine.
//!
//! RAM occupies the low address range. Memory-mapped devices can be registered
//! at non-overlapping physical address ranges as the virtual hardware grows.

use core::any::Any;
use core::fmt;

/// The kind of access recorded by the system bus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BusAccessKind {
    Read,
    Write,
}

/// A record of the most recent successful bus transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BusAccess {
    pub sequence: u64,
    pub kind: BusAccessKind,
    pub address: u64,
    pub width: usize,
}

/// Errors that can occur while decoding or completing a bus transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BusError {
    AddressOverflow,
    UnmappedAddress { address: u64, width: usize },
    MappingHasZeroSize,
    MappingOverlaps { base: u64, size: u64 },
    DeviceFault { address: u64, code: u32 },
}

impl fmt::Display for BusError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AddressOverflow => formatter.write_str("bus address range overflowed"),
            Self::UnmappedAddress { address, width } => write!(
                formatter,
                "no X8A7 bus mapping covers 0x{address:X} ({width} bytes)"
            ),
            Self::MappingHasZeroSize => formatter.write_str("bus device mapping cannot be empty"),
            Self::MappingOverlaps { base, size } => write!(
                formatter,
                "bus mapping at 0x{base:X} ({size} bytes) overlaps an existing region"
            ),
            Self::DeviceFault { address, code } => write!(
                formatter,
                "device at 0x{address:X} reported fault 0x{code:X}"
            ),
        }
    }
}

impl std::error::Error for BusError {}

/// A component that responds to reads and writes in its assigned MMIO range.
///
/// Device offsets are relative to the device's mapped base address. The device
/// owns the meaning and side effects of its registers.
pub trait BusDevice: Any {
    fn read(&mut self, offset: u64, output: &mut [u8]) -> Result<(), u32>;
    fn write(&mut self, offset: u64, input: &[u8]) -> Result<(), u32>;

    /// Advance the device by one successfully completed CPU instruction.
    fn tick(&mut self) {}

    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

/// Interface used by the CPU to fetch instructions and access data.
pub trait Bus {
    fn read(&mut self, address: u64, output: &mut [u8]) -> Result<(), BusError>;
    fn write(&mut self, address: u64, input: &[u8]) -> Result<(), BusError>;
}

/// A system bus with low-address RAM and optional memory-mapped devices.
pub struct SystemBus {
    ram: Vec<u8>,
    devices: Vec<DeviceMapping>,
    access_count: u64,
    last_access: Option<BusAccess>,
}

struct DeviceMapping {
    base: u64,
    size: u64,
    device: Box<dyn BusDevice>,
}

impl SystemBus {
    /// Create a system bus with zero-filled RAM beginning at physical address 0.
    pub fn new(ram_bytes: usize) -> Result<Self, BusError> {
        let mut ram = Vec::new();
        ram.try_reserve_exact(ram_bytes)
            .map_err(|_| BusError::AddressOverflow)?;
        ram.resize(ram_bytes, 0);

        Ok(Self {
            ram,
            devices: Vec::new(),
            access_count: 0,
            last_access: None,
        })
    }

    /// Map a device into physical address space.
    ///
    /// The mapping must not overlap RAM or another device. A transaction must
    /// fit entirely inside one mapping; accesses do not silently spill across
    /// RAM/device boundaries.
    pub fn map_device(
        &mut self,
        base: u64,
        size: u64,
        device: impl BusDevice + 'static,
    ) -> Result<(), BusError> {
        if size == 0 {
            return Err(BusError::MappingHasZeroSize);
        }
        let end = base.checked_add(size).ok_or(BusError::AddressOverflow)?;

        let ram_end = self.ram.len() as u64;
        if base < ram_end && end > 0 {
            return Err(BusError::MappingOverlaps { base, size });
        }

        for existing in &self.devices {
            let existing_end = existing
                .base
                .checked_add(existing.size)
                .ok_or(BusError::AddressOverflow)?;
            if base < existing_end && end > existing.base {
                return Err(BusError::MappingOverlaps { base, size });
            }
        }

        self.devices.push(DeviceMapping {
            base,
            size,
            device: Box::new(device),
        });
        self.devices.sort_by_key(|mapping| mapping.base);
        Ok(())
    }

    #[must_use]
    pub fn ram(&self) -> &[u8] {
        &self.ram
    }

    #[must_use]
    pub fn ram_mut(&mut self) -> &mut [u8] {
        &mut self.ram
    }

    #[must_use]
    pub const fn access_count(&self) -> u64 {
        self.access_count
    }

    #[must_use]
    pub const fn last_access(&self) -> Option<BusAccess> {
        self.last_access
    }

    /// Borrow a mapped device by its base address and concrete Rust type.
    #[must_use]
    pub fn device<T: Any>(&self, base: u64) -> Option<&T> {
        self.devices
            .iter()
            .find(|mapping| mapping.base == base)?
            .device
            .as_any()
            .downcast_ref::<T>()
    }

    /// Mutably borrow a mapped device by its base address and concrete type.
    #[must_use]
    pub fn device_mut<T: Any>(&mut self, base: u64) -> Option<&mut T> {
        self.devices
            .iter_mut()
            .find(|mapping| mapping.base == base)?
            .device
            .as_any_mut()
            .downcast_mut::<T>()
    }

    /// Advance every mapped device by one completed CPU instruction.
    pub fn tick_devices(&mut self) {
        for mapping in &mut self.devices {
            mapping.device.tick();
        }
    }

    fn record_access(&mut self, kind: BusAccessKind, address: u64, width: usize) {
        self.access_count = self.access_count.wrapping_add(1);
        self.last_access = Some(BusAccess {
            sequence: self.access_count,
            kind,
            address,
            width,
        });
    }

    fn device_index(&self, address: u64, width: usize) -> Result<usize, BusError> {
        let end = address
            .checked_add(width as u64)
            .ok_or(BusError::AddressOverflow)?;

        self.devices
            .iter()
            .position(|mapping| {
                let mapping_end = mapping.base + mapping.size;
                address >= mapping.base && end <= mapping_end
            })
            .ok_or(BusError::UnmappedAddress { address, width })
    }
}

impl Bus for SystemBus {
    fn read(&mut self, address: u64, output: &mut [u8]) -> Result<(), BusError> {
        if output.is_empty() {
            return Ok(());
        }

        let end = address
            .checked_add(output.len() as u64)
            .ok_or(BusError::AddressOverflow)?;

        if end <= self.ram.len() as u64 {
            let start = usize::try_from(address).map_err(|_| BusError::AddressOverflow)?;
            let finish = start + output.len();
            output.copy_from_slice(&self.ram[start..finish]);
            self.record_access(BusAccessKind::Read, address, output.len());
            return Ok(());
        }

        let index = self.device_index(address, output.len())?;
        let offset = address - self.devices[index].base;
        self.devices[index]
            .device
            .read(offset, output)
            .map_err(|code| BusError::DeviceFault { address, code })?;
        self.record_access(BusAccessKind::Read, address, output.len());
        Ok(())
    }

    fn write(&mut self, address: u64, input: &[u8]) -> Result<(), BusError> {
        if input.is_empty() {
            return Ok(());
        }

        let end = address
            .checked_add(input.len() as u64)
            .ok_or(BusError::AddressOverflow)?;

        if end <= self.ram.len() as u64 {
            let start = usize::try_from(address).map_err(|_| BusError::AddressOverflow)?;
            let finish = start + input.len();
            self.ram[start..finish].copy_from_slice(input);
            self.record_access(BusAccessKind::Write, address, input.len());
            return Ok(());
        }

        let index = self.device_index(address, input.len())?;
        let offset = address - self.devices[index].base;
        self.devices[index]
            .device
            .write(offset, input)
            .map_err(|code| BusError::DeviceFault { address, code })?;
        self.record_access(BusAccessKind::Write, address, input.len());
        Ok(())
    }
}

/// Adapts a plain byte slice to the bus interface for standalone CPU tests.
pub struct RamBus<'a> {
    ram: &'a mut [u8],
}

impl<'a> RamBus<'a> {
    #[must_use]
    pub fn new(ram: &'a mut [u8]) -> Self {
        Self { ram }
    }
}

impl Bus for RamBus<'_> {
    fn read(&mut self, address: u64, output: &mut [u8]) -> Result<(), BusError> {
        let start = usize::try_from(address).map_err(|_| BusError::AddressOverflow)?;
        let end = start
            .checked_add(output.len())
            .ok_or(BusError::AddressOverflow)?;
        let source = self.ram.get(start..end).ok_or(BusError::UnmappedAddress {
            address,
            width: output.len(),
        })?;
        output.copy_from_slice(source);
        Ok(())
    }

    fn write(&mut self, address: u64, input: &[u8]) -> Result<(), BusError> {
        let start = usize::try_from(address).map_err(|_| BusError::AddressOverflow)?;
        let end = start
            .checked_add(input.len())
            .ok_or(BusError::AddressOverflow)?;
        let destination = self
            .ram
            .get_mut(start..end)
            .ok_or(BusError::UnmappedAddress {
                address,
                width: input.len(),
            })?;
        destination.copy_from_slice(input);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct TestDevice {
        registers: [u8; 16],
    }

    impl BusDevice for TestDevice {
        fn as_any(&self) -> &dyn Any {
            self
        }

        fn as_any_mut(&mut self) -> &mut dyn Any {
            self
        }

        fn read(&mut self, offset: u64, output: &mut [u8]) -> Result<(), u32> {
            let start = usize::try_from(offset).map_err(|_| 1_u32)?;
            let end = start.checked_add(output.len()).ok_or(1_u32)?;
            let source = self.registers.get(start..end).ok_or(2_u32)?;
            output.copy_from_slice(source);
            Ok(())
        }

        fn write(&mut self, offset: u64, input: &[u8]) -> Result<(), u32> {
            let start = usize::try_from(offset).map_err(|_| 1_u32)?;
            let end = start.checked_add(input.len()).ok_or(1_u32)?;
            let destination = self.registers.get_mut(start..end).ok_or(2_u32)?;
            destination.copy_from_slice(input);
            Ok(())
        }
    }

    #[test]
    fn ram_reads_and_writes_are_recorded() {
        let mut bus = SystemBus::new(64).expect("bus allocation");
        bus.write(8, &[0xAA, 0x55]).expect("RAM write");

        let mut output = [0; 2];
        bus.read(8, &mut output).expect("RAM read");

        assert_eq!(output, [0xAA, 0x55]);
        assert_eq!(bus.access_count(), 2);
        assert_eq!(
            bus.last_access(),
            Some(BusAccess {
                sequence: 2,
                kind: BusAccessKind::Read,
                address: 8,
                width: 2,
            })
        );
    }

    #[test]
    fn mapped_device_receives_relative_offsets() {
        let mut bus = SystemBus::new(64).expect("bus allocation");
        bus.map_device(0xFFFF_0000, 16, TestDevice::default())
            .expect("device mapping");

        bus.write(0xFFFF_0004, &[0x42]).expect("device write");
        let mut output = [0];
        bus.read(0xFFFF_0004, &mut output).expect("device read");

        assert_eq!(output, [0x42]);
    }

    #[test]
    fn overlapping_device_mappings_are_rejected() {
        let mut bus = SystemBus::new(64).expect("bus allocation");
        bus.map_device(0x1000, 16, TestDevice::default())
            .expect("first mapping");

        assert_eq!(
            bus.map_device(0x1008, 16, TestDevice::default()),
            Err(BusError::MappingOverlaps {
                base: 0x1008,
                size: 16,
            })
        );
    }

    #[test]
    fn accesses_outside_ram_and_devices_are_unmapped() {
        let mut bus = SystemBus::new(64).expect("bus allocation");
        let mut byte = [0];

        assert_eq!(
            bus.read(64, &mut byte),
            Err(BusError::UnmappedAddress {
                address: 64,
                width: 1,
            })
        );
    }
}
