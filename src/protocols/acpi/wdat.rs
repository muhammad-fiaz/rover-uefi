//! # WDAT
//!
//! ACPI Watchdog Action Table (WDAT) parsing and structures.
//!
//! The WDAT table describes hardware watchdog timers, instruction entries,
//! and action codes according to the ACPI Hardware Watchdog Action Table specification.

use crate::protocols::acpi::header::parse_header;
use crate::protocols::acpi::types::SIG_WDAT;

/// WDAT Watchdog action codes.
pub mod wdat_action {
    /// Reset the watchdog timer.
    pub const RESET: u8 = 0x01;
    /// Query the current countdown value.
    pub const QUERY_CURRENT_COUNTDOWN: u8 = 0x04;
    /// Query the countdown period.
    pub const QUERY_COUNTDOWN_PERIOD: u8 = 0x05;
    /// Set the countdown value.
    pub const SET_COUNTDOWN: u8 = 0x06;
    /// Query watchdog running status.
    pub const QUERY_RUNNING_STATE: u8 = 0x08;
    /// Set watchdog running state.
    pub const SET_RUNNING_STATE: u8 = 0x09;
    /// Query watchdog stopped in sleep state.
    pub const QUERY_STOPPED_STATE: u8 = 0x0A;
    /// Set watchdog stopped in sleep state.
    pub const SET_STOPPED_STATE: u8 = 0x0B;
    /// Query watchdog reboot status.
    pub const QUERY_REBOOT_STATUS: u8 = 0x10;
    /// Set watchdog reboot status.
    pub const SET_REBOOT_STATUS: u8 = 0x11;
    /// Query watchdog boot status.
    pub const QUERY_BOOT_STATUS: u8 = 0x20;
    /// Set watchdog boot status.
    pub const SET_BOOT_STATUS: u8 = 0x21;
}

/// Watchdog instruction entry flags.
pub mod wdat_flags {
    /// Instruction operates as a read (read-modify-write if mask is non-zero).
    pub const READ_VALUE: u8 = 0x00;
    /// Instruction operates as a write.
    pub const WRITE_VALUE: u8 = 0x02;
    /// Instruction preserves unused bits via mask.
    pub const PRESERVE_REGISTER: u8 = 0x01;
}

/// A parsed WDAT instruction entry (28 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WdatInstruction {
    /// Watchdog action code.
    pub action: u8,
    /// Instruction flags (Read/Write/Preserve).
    pub instruction_flags: u8,
    /// Address space ID (0 = System Memory, 1 = System I/O, 2 = PCI Config).
    pub address_space_id: u8,
    /// Register bit width.
    pub register_bit_width: u8,
    /// Register bit offset.
    pub register_bit_offset: u8,
    /// Access size.
    pub access_size: u8,
    /// 64-bit physical or I/O address.
    pub address: u64,
    /// Comparison/write value.
    pub value: u32,
    /// Bitmask.
    pub mask: u32,
}

/// Parsed WDAT table information.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WdatInfo {
    /// PCI Segment number.
    pub pci_segment: u16,
    /// PCI Bus number.
    pub pci_bus: u8,
    /// PCI Device number.
    pub pci_device: u8,
    /// PCI Function number.
    pub pci_function: u8,
    /// Timer period in milliseconds.
    pub timer_period: u32,
    /// Maximum countdown value.
    pub max_countdown: u32,
    /// Minimum countdown value.
    pub min_countdown: u32,
    /// Watchdog flags (bit 0: Enabled, bit 7: Stopped in sleep).
    pub flags: u8,
    /// Number of watchdog instruction entries.
    pub entry_count: u32,
}

/// Parses a WDAT table buffer.
///
/// Returns `None` if the buffer is malformed, shorter than 64 bytes, or fails checksum validation.
#[must_use]
pub fn parse_wdat(buffer: &[u8]) -> Option<WdatInfo> {
    let header = parse_header(buffer)?;
    if header.signature != SIG_WDAT {
        return None;
    }
    let table_length = usize::try_from(header.length).ok()?;
    if table_length < 64 || buffer.len() < table_length {
        return None;
    }

    let pci_segment = u16::from_le_bytes([*buffer.get(40)?, *buffer.get(41)?]);
    let pci_bus = *buffer.get(42)?;
    let pci_device = *buffer.get(43)?;
    let pci_function = *buffer.get(44)?;

    let mut timer_period_bytes = [0_u8; 4];
    timer_period_bytes.copy_from_slice(buffer.get(48..52)?);
    let mut max_countdown_bytes = [0_u8; 4];
    max_countdown_bytes.copy_from_slice(buffer.get(52..56)?);
    let mut min_countdown_bytes = [0_u8; 4];
    min_countdown_bytes.copy_from_slice(buffer.get(56..60)?);

    let flags = *buffer.get(60)?;
    let mut entry_count_bytes = [0_u8; 4];
    entry_count_bytes.copy_from_slice(buffer.get(64..68)?);

    Some(WdatInfo {
        pci_segment,
        pci_bus,
        pci_device,
        pci_function,
        timer_period: u32::from_le_bytes(timer_period_bytes),
        max_countdown: u32::from_le_bytes(max_countdown_bytes),
        min_countdown: u32::from_le_bytes(min_countdown_bytes),
        flags,
        entry_count: u32::from_le_bytes(entry_count_bytes),
    })
}

/// Parses the WDAT instruction entry at index `index`.
#[must_use]
pub fn parse_wdat_instruction(buffer: &[u8], index: usize) -> Option<WdatInstruction> {
    let base = 68 + (index * 28);
    if buffer.len() < base + 28 {
        return None;
    }

    let action = *buffer.get(base)?;
    let instruction_flags = *buffer.get(base + 1)?;
    let address_space_id = *buffer.get(base + 4)?;
    let register_bit_width = *buffer.get(base + 5)?;
    let register_bit_offset = *buffer.get(base + 6)?;
    let access_size = *buffer.get(base + 7)?;

    let mut addr_bytes = [0_u8; 8];
    addr_bytes.copy_from_slice(buffer.get(base + 8..base + 16)?);
    let mut val_bytes = [0_u8; 4];
    val_bytes.copy_from_slice(buffer.get(base + 16..base + 20)?);
    let mut mask_bytes = [0_u8; 4];
    mask_bytes.copy_from_slice(buffer.get(base + 20..base + 24)?);

    Some(WdatInstruction {
        action,
        instruction_flags,
        address_space_id,
        register_bit_width,
        register_bit_offset,
        access_size,
        address: u64::from_le_bytes(addr_bytes),
        value: u32::from_le_bytes(val_bytes),
        mask: u32::from_le_bytes(mask_bytes),
    })
}
