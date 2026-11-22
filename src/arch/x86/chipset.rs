// SPDX-License-Identifier: Apache-2.0
//! # Q35 and i440FX Chipset and Host Bridge Register Definitions
//!
//! Provides PCI configuration offsets, shadow RAM Programmable Attribute Map (`PAM`)
//! registers, System Management RAM (`SMRAM`) control, ACPI Power Management Base
//! (`PMBASE`), Software SMI triggering, and TCO Watchdog registers for standard PC
//! and QEMU virtual platforms.

#![allow(clippy::doc_markdown)]

/// PCI Configuration offset for PAM0 (controls 0x000F_0000 - 0x000F_FFFF BIOS range).
pub const I440FX_PAM0: u8 = 0x59;
/// PCI Configuration offset for PAM1 (controls 0x000C_0000 - 0x000C_7FFF video/expansion ROM).
pub const I440FX_PAM1: u8 = 0x5A;
/// PCI Configuration offset for PAM2 (controls 0x000C_8000 - 0x000C_FFFF expansion ROM).
pub const I440FX_PAM2: u8 = 0x5B;
/// PCI Configuration offset for PAM3 (controls 0x000D_0000 - 0x000D_7FFF expansion ROM).
pub const I440FX_PAM3: u8 = 0x5C;
/// PCI Configuration offset for PAM4 (controls 0x000D_8000 - 0x000D_FFFF expansion ROM).
pub const I440FX_PAM4: u8 = 0x5D;
/// PCI Configuration offset for PAM5 (controls 0x000E_0000 - 0x000E_7FFF lower system BIOS).
pub const I440FX_PAM5: u8 = 0x5E;
/// PCI Configuration offset for PAM6 (controls 0x000E_8000 - 0x000E_FFFF upper system BIOS).
pub const I440FX_PAM6: u8 = 0x5F;

/// PAM attribute: Region is disabled / reads and writes directed to PCI.
pub const PAM_ATTR_DISABLED: u8 = 0x00;
/// PAM attribute: Read enabled from system RAM.
pub const PAM_ATTR_READ_ONLY: u8 = 0x01;
/// PAM attribute: Write enabled to system RAM.
pub const PAM_ATTR_WRITE_ONLY: u8 = 0x02;
/// PAM attribute: Read and write enabled to system RAM (shadow RAM active).
pub const PAM_ATTR_READ_WRITE: u8 = 0x03;

/// PCI Configuration offset for i440FX SMRAM Control register.
pub const I440FX_SMRAM: u8 = 0x72;
/// PCI Configuration offset for Q35 MCH SMRAM Control register.
pub const Q35_SMRAM: u8 = 0x9D;

/// SMRAM Control: Global SMRAM Enable bit (`G_SMRAME`).
pub const SMRAM_G_SMRAME: u8 = 1 << 3;
/// SMRAM Control: SMRAM Lock bit (`D_LCK`).
pub const SMRAM_D_LCK: u8 = 1 << 4;
/// SMRAM Control: SMRAM Close bit (`D_CLS`).
pub const SMRAM_D_CLS: u8 = 1 << 5;
/// SMRAM Control: SMRAM Open bit (`D_OPEN`).
pub const SMRAM_D_OPEN: u8 = 1 << 6;

/// Standard I/O port for Advanced Power Management Control (`APM_CNT`, triggers SW SMI).
pub const APM_CNT_PORT: u16 = 0xB2;
/// Standard I/O port for Advanced Power Management Status (`APM_STS`).
pub const APM_STS_PORT: u16 = 0xB3;

/// Q35 / ICH9 Root Complex Base Address register offset in LPC bridge (D31:F0).
pub const ICH9_LPC_RCBA: u8 = 0xF0;
/// Q35 / ICH9 Power Management Base Address register offset in LPC bridge.
pub const ICH9_LPC_PMBASE: u8 = 0x40;

/// Offset from PMBASE for SMI Enable register (`SMI_EN`).
pub const PMBASE_OFFSET_SMI_EN: u16 = 0x30;
/// Offset from PMBASE for SMI Status register (`SMI_STS`).
pub const PMBASE_OFFSET_SMI_STS: u16 = 0x34;

/// SMI Enable bit: Global SMI enable.
pub const SMI_EN_GBL_SMI: u32 = 1 << 0;
/// SMI Enable bit: APMC (software SMI from port 0xB2) enable.
pub const SMI_EN_APMC: u32 = 1 << 5;
/// SMI Enable bit: TCO timer SMI enable.
pub const SMI_EN_TCO: u32 = 1 << 13;

/// SMI Status bit: Software SMI triggered via `APM_CNT`.
pub const SMI_STS_APM: u32 = 1 << 5;
/// SMI Status bit: TCO timer SMI triggered.
pub const SMI_STS_TCO: u32 = 1 << 13;

/// Offset from PMBASE for TCO Watchdog reload timer register (`TCO_RLD`).
pub const PMBASE_OFFSET_TCO_RLD: u16 = 0x60;
/// Offset from PMBASE for TCO Watchdog Status 1 register (`TCO1_STS`).
pub const PMBASE_OFFSET_TCO1_STS: u16 = 0x64;
/// Offset from PMBASE for TCO Watchdog Control 1 register (`TCO1_CNT`).
pub const PMBASE_OFFSET_TCO1_CNT: u16 = 0x68;

/// Encodes two 4-bit PAM attributes (for lower and upper 16 KiB / 32 KiB range) into a byte.
#[must_use]
pub const fn encode_pam_byte(lower_attr: u8, upper_attr: u8) -> u8 {
    (lower_attr & 0x03) | ((upper_attr & 0x03) << 4)
}
