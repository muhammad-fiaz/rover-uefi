//! # WSMT
//!
//! Windows SMM Security Mitigations Table (WSMT) parsing and flags.
//!
//! Published by UEFI firmware to confirm to the operating system that
//! SMM communication buffers and resources are protected against confused-deputy attacks.

use crate::protocols::acpi::header::parse_header;
use crate::protocols::acpi::types::SIG_WSMT;

/// Protection flags reported by the WSMT table.
pub mod wsmt_flags {
    /// Firmware validates that all communication buffers reside in standard non-SMRAM memory.
    pub const FIXED_COMM_BUFFERS: u32 = 1 << 0;
    /// Firmware validates nested pointers inside communication buffers.
    pub const COMM_BUFFER_NESTED_PTR_PROTECTION: u32 = 1 << 1;
    /// Firmware protects system resources against modification during SMM runtime.
    pub const SYSTEM_RESOURCE_PROTECTION: u32 = 1 << 2;
}

/// Parsed WSMT table information.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WsmtInfo {
    /// SMM security mitigation flags (see [`wsmt_flags`]).
    pub protection_flags: u32,
}

impl WsmtInfo {
    /// Returns `true` if fixed communication buffers validation is supported.
    #[must_use]
    pub const fn has_fixed_comm_buffers(&self) -> bool {
        (self.protection_flags & wsmt_flags::FIXED_COMM_BUFFERS) != 0
    }

    /// Returns `true` if nested pointer protection in communication buffers is enabled.
    #[must_use]
    pub const fn has_nested_ptr_protection(&self) -> bool {
        (self.protection_flags & wsmt_flags::COMM_BUFFER_NESTED_PTR_PROTECTION) != 0
    }

    /// Returns `true` if system resource protection is enabled.
    #[must_use]
    pub const fn has_system_resource_protection(&self) -> bool {
        (self.protection_flags & wsmt_flags::SYSTEM_RESOURCE_PROTECTION) != 0
    }
}

/// Parses a WSMT table buffer.
///
/// Returns `None` if the buffer is shorter than 40 bytes, has an invalid signature,
/// or fails checksum validation.
#[must_use]
pub fn parse_wsmt(buffer: &[u8]) -> Option<WsmtInfo> {
    let header = parse_header(buffer)?;
    if header.signature != SIG_WSMT {
        return None;
    }
    let table_length = usize::try_from(header.length).ok()?;
    if table_length < 40 || buffer.len() < table_length {
        return None;
    }

    let mut flags_bytes = [0_u8; 4];
    flags_bytes.copy_from_slice(buffer.get(36..40)?);
    Some(WsmtInfo {
        protection_flags: u32::from_le_bytes(flags_bytes),
    })
}
