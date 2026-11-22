// SPDX-License-Identifier: Apache-2.0
//! # Flattened Device Tree (FDT) Parser and Decoder
//!
//! Provides zero-allocation, `#![no_std]` binary parsing and traversal of
//! standard Devicetree (`DTB` / `FDT`) blobs, as specified in the Devicetree
//! Specification Release 0.4.
//!
//! Widely used for hardware discovery on ARM, `AArch64`, and RISC-V systems,
//! QEMU virtual platforms, and embedded firmware handoff.

use core::mem::size_of;

/// Standard FDT magic number (`0xD00D_FEED` in big-endian).
pub const FDT_MAGIC: u32 = 0xD00D_FEED;

/// Node structure token: Begin node.
pub const FDT_BEGIN_NODE: u32 = 0x0000_0001;
/// Node structure token: End node.
pub const FDT_END_NODE: u32 = 0x0000_0002;
/// Node structure token: Property definition.
pub const FDT_PROP: u32 = 0x0000_0003;
/// Node structure token: No-operation / padding.
pub const FDT_NOP: u32 = 0x0000_0004;
/// Node structure token: End of structure block.
pub const FDT_END: u32 = 0x0000_0009;

/// Errors returned while parsing or traversing a Flattened Device Tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FdtError {
    /// Buffer is smaller than the 40-byte FDT header.
    BufferTooSmall,
    /// Invalid magic number (expected `0xD00D_FEED`).
    InvalidMagic,
    /// `totalsize` in header exceeds the available buffer length.
    LengthExceedsBuffer,
    /// Structure or string block offsets point outside the buffer.
    InvalidOffset,
    /// Unsupported FDT version (expected >= 16).
    UnsupportedVersion,
    /// Corrupt structure block or unexpected token encountered.
    MalformedStructure,
    /// Target node or property not found.
    NotFound,
}

/// Flattened Device Tree header (`fdt_header`).
#[repr(C, packed)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FdtHeader {
    /// Magic number (must equal `FDT_MAGIC`).
    pub magic: u32,
    /// Total size in bytes of the device tree data structure.
    pub totalsize: u32,
    /// Offset in bytes from start of header to structure block.
    pub off_dt_struct: u32,
    /// Offset in bytes from start of header to strings block.
    pub off_dt_strings: u32,
    /// Offset in bytes from start of header to memory reservation block.
    pub off_mem_rsvmap: u32,
    /// Specification version of the device tree structure.
    pub version: u32,
    /// Lowest compatible specification version.
    pub last_comp_version: u32,
    /// Physical ID of the system's boot CPU.
    pub boot_cpuid_phys: u32,
    /// Length in bytes of the strings block.
    pub size_dt_strings: u32,
    /// Length in bytes of the structure block.
    pub size_dt_struct: u32,
}

/// Memory reservation entry in the FDT reservation block.
#[repr(C, packed)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FdtReserveEntry {
    /// Physical base address of reserved region.
    pub address: u64,
    /// Size of reserved region in bytes.
    pub size: u64,
}

/// Zero-allocation parser for Flattened Device Tree binary structures.
pub struct FdtReader<'a> {
    data: &'a [u8],
    header: FdtHeader,
}

impl<'a> FdtReader<'a> {
    /// Parses and validates an FDT buffer header.
    ///
    /// # Errors
    ///
    /// Returns an error if the buffer is too small, has an invalid magic number,
    /// or has inconsistent structure offsets.
    pub fn new(data: &'a [u8]) -> Result<Self, FdtError> {
        if data.len() < size_of::<FdtHeader>() {
            return Err(FdtError::BufferTooSmall);
        }

        let magic = u32::from_be_bytes([data[0], data[1], data[2], data[3]]);
        if magic != FDT_MAGIC {
            return Err(FdtError::InvalidMagic);
        }

        let totalsize = u32::from_be_bytes([data[4], data[5], data[6], data[7]]);
        let off_dt_struct = u32::from_be_bytes([data[8], data[9], data[10], data[11]]);
        let off_dt_strings = u32::from_be_bytes([data[12], data[13], data[14], data[15]]);
        let off_mem_rsvmap = u32::from_be_bytes([data[16], data[17], data[18], data[19]]);
        let version = u32::from_be_bytes([data[20], data[21], data[22], data[23]]);
        let last_comp_version = u32::from_be_bytes([data[24], data[25], data[26], data[27]]);
        let boot_cpuid_phys = u32::from_be_bytes([data[28], data[29], data[30], data[31]]);
        let size_dt_strings = u32::from_be_bytes([data[32], data[33], data[34], data[35]]);
        let size_dt_struct = u32::from_be_bytes([data[36], data[37], data[38], data[39]]);

        let totalsize_usize = totalsize as usize;
        if data.len() < totalsize_usize {
            return Err(FdtError::LengthExceedsBuffer);
        }

        if (off_dt_struct as usize) + (size_dt_struct as usize) > totalsize_usize
            || (off_dt_strings as usize) + (size_dt_strings as usize) > totalsize_usize
            || (off_mem_rsvmap as usize) > totalsize_usize
        {
            return Err(FdtError::InvalidOffset);
        }

        let header = FdtHeader {
            magic,
            totalsize,
            off_dt_struct,
            off_dt_strings,
            off_mem_rsvmap,
            version,
            last_comp_version,
            boot_cpuid_phys,
            size_dt_strings,
            size_dt_struct,
        };

        Ok(Self { data, header })
    }

    /// Returns the parsed FDT header.
    #[must_use]
    pub const fn header(&self) -> &FdtHeader {
        &self.header
    }

    /// Returns the raw string at string table offset `name_offset`.
    #[must_use]
    pub fn get_string(&self, name_offset: u32) -> Option<&'a str> {
        let strings_base = self.header.off_dt_strings as usize;
        let start = strings_base + (name_offset as usize);
        if start >= strings_base + (self.header.size_dt_strings as usize) {
            return None;
        }

        let mut end = start;
        while end < self.data.len() && self.data[end] != 0 {
            end += 1;
        }

        core::str::from_utf8(&self.data[start..end]).ok()
    }

    /// Finds a property in the root node matching `prop_name`.
    #[must_use]
    pub fn get_root_property(&self, prop_name: &str) -> Option<&'a [u8]> {
        let mut offset = self.header.off_dt_struct as usize;
        let end = offset + (self.header.size_dt_struct as usize);

        // First token must be FDT_BEGIN_NODE
        if offset + 4 > end {
            return None;
        }
        let token = u32::from_be_bytes([
            self.data[offset],
            self.data[offset + 1],
            self.data[offset + 2],
            self.data[offset + 3],
        ]);
        if token != FDT_BEGIN_NODE {
            return None;
        }
        offset += 4;

        // Skip root node name (which is empty string followed by 4-byte padding)
        while offset < end && self.data[offset] != 0 {
            offset += 1;
        }
        offset += 1;
        // Align to 4 bytes
        offset = (offset + 3) & !3;

        // Traverse properties in root node
        while offset + 4 <= end {
            let tok = u32::from_be_bytes([
                self.data[offset],
                self.data[offset + 1],
                self.data[offset + 2],
                self.data[offset + 3],
            ]);
            offset += 4;

            match tok {
                FDT_PROP => {
                    if offset + 8 > end {
                        return None;
                    }
                    let val_len = u32::from_be_bytes([
                        self.data[offset],
                        self.data[offset + 1],
                        self.data[offset + 2],
                        self.data[offset + 3],
                    ]) as usize;
                    let name_off = u32::from_be_bytes([
                        self.data[offset + 4],
                        self.data[offset + 5],
                        self.data[offset + 6],
                        self.data[offset + 7],
                    ]);
                    offset += 8;

                    if offset + val_len > end {
                        return None;
                    }
                    let prop_value = &self.data[offset..offset + val_len];
                    offset = (offset + val_len + 3) & !3;

                    if self.get_string(name_off) == Some(prop_name) {
                        return Some(prop_value);
                    }
                }
                FDT_NOP => {}
                _ => break,
            }
        }

        None
    }

    /// Reads a 32-bit big-endian integer from a property value slice.
    #[must_use]
    pub fn read_u32(prop: &[u8]) -> Option<u32> {
        if prop.len() < 4 {
            None
        } else {
            Some(u32::from_be_bytes([prop[0], prop[1], prop[2], prop[3]]))
        }
    }

    /// Reads a 64-bit big-endian integer from a property value slice.
    #[must_use]
    pub fn read_u64(prop: &[u8]) -> Option<u64> {
        if prop.len() < 8 {
            None
        } else {
            Some(u64::from_be_bytes([
                prop[0], prop[1], prop[2], prop[3], prop[4], prop[5], prop[6], prop[7],
            ]))
        }
    }
}
