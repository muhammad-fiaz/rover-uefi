//! # Advanced Host Controller Interface (AHCI)
//!
//! Complete definitions for the Serial ATA Advanced Host Controller Interface (AHCI 1.3.1)
//! specification, covering Generic Host Control (GHC) registers, port control blocks,
//! Frame Information Structure (FIS) packets, command headers, PRDT entries, and received FIS buffers.

use crate::arch::common::mmio::{read_u32, write_u32};

/// AHCI Generic Host Control register block size in bytes (before port registers).
pub const AHCI_GHC_REG_SIZE: usize = 0x100;
/// Size of each AHCI port register block in bytes.
pub const AHCI_PORT_REG_SIZE: usize = 0x80;
/// Maximum number of ports supported by an AHCI controller.
pub const AHCI_MAX_PORTS: usize = 32;
/// Maximum number of command slots per port.
pub const AHCI_MAX_COMMAND_SLOTS: u8 = 32;

// Generic Host Control Register Offsets
/// Host Capabilities (`CAP`).
pub const AHCI_GHC_CAP: usize = 0x00;
/// Global Host Control (`GHC`).
pub const AHCI_GHC_GHC: usize = 0x04;
/// Interrupt Status (`IS`).
pub const AHCI_GHC_IS: usize = 0x08;
/// Ports Implemented (`PI`).
pub const AHCI_GHC_PI: usize = 0x0C;
/// AHCI Version (`VS`).
pub const AHCI_GHC_VS: usize = 0x10;
/// Command Completion Coalescing Control (`CCC_CTL`).
pub const AHCI_GHC_CCC_CTL: usize = 0x14;
/// Command Completion Coalescing Ports (`CCC_PORTS`).
pub const AHCI_GHC_CCC_PORTS: usize = 0x18;
/// Enclosure Management Location (`EM_LOC`).
pub const AHCI_GHC_EM_LOC: usize = 0x1C;
/// Enclosure Management Control (`EM_CTL`).
pub const AHCI_GHC_EM_CTL: usize = 0x20;
/// Host Capabilities Extended (`CAP2`).
pub const AHCI_GHC_CAP2: usize = 0x24;
/// BIOS/OS Handoff Control and Status (`BOHC`).
pub const AHCI_GHC_BOHC: usize = 0x28;

// Global Host Control (GHC) Register Bits
/// HBA Reset (`HR`, bit 0).
pub const AHCI_GHC_HR: u32 = 1 << 0;
/// Interrupt Enable (`IE`, bit 1).
pub const AHCI_GHC_IE: u32 = 1 << 1;
/// MSI Revert to Single Message (`MRSM`, bit 2).
pub const AHCI_GHC_MRSM: u32 = 1 << 2;
/// AHCI Enable (`AE`, bit 31).
pub const AHCI_GHC_AE: u32 = 1 << 31;

// Port Register Offsets (relative to port base)
/// Port Command List Base Address (low 32 bits, 1 KiB aligned).
pub const AHCI_PORT_CLB: usize = 0x00;
/// Port Command List Base Address Upper (high 32 bits).
pub const AHCI_PORT_CLBU: usize = 0x04;
/// Port FIS Base Address (low 32 bits, 256 bytes aligned).
pub const AHCI_PORT_FB: usize = 0x08;
/// Port FIS Base Address Upper (high 32 bits).
pub const AHCI_PORT_FBU: usize = 0x0C;
/// Port Interrupt Status (`PxIS`).
pub const AHCI_PORT_IS: usize = 0x10;
/// Port Interrupt Enable (`PxIE`).
pub const AHCI_PORT_IE: usize = 0x14;
/// Port Command and Status (`PxCMD`).
pub const AHCI_PORT_CMD: usize = 0x18;
/// Port Task File Data (`PxTFD`).
pub const AHCI_PORT_TFD: usize = 0x20;
/// Port Signature (`PxSIG`).
pub const AHCI_PORT_SIG: usize = 0x24;
/// Port Serial ATA Status (`PxSSTS`).
pub const AHCI_PORT_SSTS: usize = 0x28;
/// Port Serial ATA Control (`PxSCTL`).
pub const AHCI_PORT_SCTL: usize = 0x2C;
/// Port Serial ATA Error (`PxSERR`).
pub const AHCI_PORT_SERR: usize = 0x30;
/// Port Serial ATA Active (`PxSACT`).
pub const AHCI_PORT_SACT: usize = 0x34;
/// Port Command Issue (`PxCI`).
pub const AHCI_PORT_CI: usize = 0x38;
/// Port `SNotification` (`PxSNTF`).
pub const AHCI_PORT_SNTF: usize = 0x3C;
/// Port FIS-based Switching Control (`PxFBS`).
pub const AHCI_PORT_FBS: usize = 0x40;

// Port Command Register (PxCMD) Bits
/// Start processing command list (`ST`, bit 0).
pub const AHCI_PORT_CMD_ST: u32 = 1 << 0;
/// Spin-Up Device (`SUD`, bit 1).
pub const AHCI_PORT_CMD_SUD: u32 = 1 << 1;
/// Power On Device (`POD`, bit 2).
pub const AHCI_PORT_CMD_POD: u32 = 1 << 2;
/// Command List Override (`CLO`, bit 3).
pub const AHCI_PORT_CMD_CLO: u32 = 1 << 3;
/// FIS Receive Enable (`FRE`, bit 4).
pub const AHCI_PORT_CMD_FRE: u32 = 1 << 4;
/// FIS Receive Running (`FR`, bit 14).
pub const AHCI_PORT_CMD_FR: u32 = 1 << 14;
/// Command List Running (`CR`, bit 15).
pub const AHCI_PORT_CMD_CR: u32 = 1 << 15;
/// Device is ATAPI (`ATAPI`, bit 24).
pub const AHCI_PORT_CMD_ATAPI: u32 = 1 << 24;
/// Interface Communication Control mask (`ICC`, bits 31:28).
pub const AHCI_PORT_CMD_ICC_MASK: u32 = 0xF000_0000;
/// ICC Active state.
pub const AHCI_PORT_CMD_ICC_ACTIVE: u32 = 0x1000_0000;

// Port Task File Data (PxTFD) Bits
/// Task File Error (`ERR`, bit 0).
pub const AHCI_PORT_TFD_ERR: u32 = 1 << 0;
/// Data Transfer Requested (`DRQ`, bit 3).
pub const AHCI_PORT_TFD_DRQ: u32 = 1 << 3;
/// Device Busy (`BSY`, bit 7).
pub const AHCI_PORT_TFD_BSY: u32 = 1 << 7;

// Device Signature Constants
/// SATA disk drive signature (`0x00000101`).
pub const AHCI_SIG_SATA: u32 = 0x0000_0101;
/// ATAPI optical/tape drive signature (`0xEB140101`).
pub const AHCI_SIG_ATAPI: u32 = 0xEB14_0101;
/// Enclosure Management Bridge (`SEMB`) signature (`0xC33C0101`).
pub const AHCI_SIG_SEMB: u32 = 0xC33C_0101;
/// Port Multiplier signature (`0x96690101`).
pub const AHCI_SIG_PM: u32 = 0x9669_0101;

// Port SSTS Device Detection Constants
/// Device detection mask (`DET`, bits 3:0).
pub const AHCI_PORT_SSTS_DET_MASK: u32 = 0x0F;
/// Device detected and PHY communication established.
pub const AHCI_PORT_SSTS_DET_PRESENT: u32 = 0x03;
/// Interface Power Management mask (`IPM`, bits 11:8).
pub const AHCI_PORT_SSTS_IPM_MASK: u32 = 0x0F00;
/// Interface in active state.
pub const AHCI_PORT_SSTS_IPM_ACTIVE: u32 = 0x0100;

// Frame Information Structure (FIS) Types
/// Register FIS - Host to Device.
pub const FIS_TYPE_REG_H2D: u8 = 0x27;
/// Register FIS - Device to Host.
pub const FIS_TYPE_REG_D2H: u8 = 0x34;
/// DMA Activate FIS - Device to Host.
pub const FIS_TYPE_DMA_ACTIVATE: u8 = 0x39;
/// DMA Setup FIS - Bidirectional.
pub const FIS_TYPE_DMA_SETUP: u8 = 0x41;
/// Data FIS - Bidirectional.
pub const FIS_TYPE_DATA: u8 = 0x46;
/// BIST Activate FIS - Bidirectional.
pub const FIS_TYPE_BIST: u8 = 0x58;
/// PIO Setup FIS - Device to Host.
pub const FIS_TYPE_PIO_SETUP: u8 = 0x5F;
/// Set Device Bits FIS - Device to Host.
pub const FIS_TYPE_SET_DEVICE_BITS: u8 = 0xA1;

/// Register FIS - Host to Device (`FisRegH2D`, 20 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C, packed)]
pub struct FisRegH2D {
    /// FIS Type (`FIS_TYPE_REG_H2D` = 0x27).
    pub fis_type: u8,
    /// Port multiplier (bits 3:0) and Command/Control bit (`C`, bit 7).
    pub pmport_c: u8,
    /// ATA Command register.
    pub command: u8,
    /// Features register low (7:0).
    pub features_low: u8,
    /// LBA low byte (7:0).
    pub lba_low: u8,
    /// LBA mid byte (15:8).
    pub lba_mid: u8,
    /// LBA high byte (23:16).
    pub lba_high: u8,
    /// Device register (bit 6: LBA mode).
    pub device: u8,
    /// LBA extended byte 3 (31:24).
    pub lba_low_exp: u8,
    /// LBA extended byte 4 (39:32).
    pub lba_mid_exp: u8,
    /// LBA extended byte 5 (47:40).
    pub lba_high_exp: u8,
    /// Features register high (15:8).
    pub features_high: u8,
    /// Sector Count low byte (7:0).
    pub count_low: u8,
    /// Sector Count high byte (15:8).
    pub count_high: u8,
    /// Isochronous command completion (`ICC`).
    pub icc: u8,
    /// Control register.
    pub control: u8,
    /// Reserved auxiliary bytes (must be 0).
    pub reserved: [u8; 4],
}

impl FisRegH2D {
    /// Creates a new Register FIS Host to Device packet configured for an ATA command.
    #[must_use]
    pub const fn new(command: u8, lba: u64, count: u16) -> Self {
        Self {
            fis_type: FIS_TYPE_REG_H2D,
            pmport_c: 0x80, // Command bit set (1 = Command, 0 = Control)
            command,
            features_low: 0,
            lba_low: (lba & 0xFF) as u8,
            lba_mid: ((lba >> 8) & 0xFF) as u8,
            lba_high: ((lba >> 16) & 0xFF) as u8,
            device: 1 << 6, // LBA mode enabled
            lba_low_exp: ((lba >> 24) & 0xFF) as u8,
            lba_mid_exp: ((lba >> 32) & 0xFF) as u8,
            lba_high_exp: ((lba >> 40) & 0xFF) as u8,
            features_high: 0,
            count_low: (count & 0xFF) as u8,
            count_high: ((count >> 8) & 0xFF) as u8,
            icc: 0,
            control: 0,
            reserved: [0; 4],
        }
    }

    /// Returns the target 48-bit Logical Block Address (`LBA`).
    #[must_use]
    pub const fn lba(&self) -> u64 {
        (self.lba_low as u64)
            | ((self.lba_mid as u64) << 8)
            | ((self.lba_high as u64) << 16)
            | ((self.lba_low_exp as u64) << 24)
            | ((self.lba_mid_exp as u64) << 32)
            | ((self.lba_high_exp as u64) << 40)
    }

    /// Returns the 16-bit sector count.
    #[must_use]
    pub const fn sector_count(&self) -> u16 {
        (self.count_low as u16) | ((self.count_high as u16) << 8)
    }
}

/// Register FIS - Device to Host (`FisRegD2H`, 20 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C, packed)]
pub struct FisRegD2H {
    /// FIS Type (`FIS_TYPE_REG_D2H` = 0x34).
    pub fis_type: u8,
    /// Port multiplier (bits 3:0) and Interrupt bit (`I`, bit 6).
    pub pmport_i: u8,
    /// ATA Status register.
    pub status: u8,
    /// ATA Error register.
    pub error: u8,
    /// LBA low byte (7:0).
    pub lba_low: u8,
    /// LBA mid byte (15:8).
    pub lba_mid: u8,
    /// LBA high byte (23:16).
    pub lba_high: u8,
    /// Device register.
    pub device: u8,
    /// LBA extended byte 3 (31:24).
    pub lba_low_exp: u8,
    /// LBA extended byte 4 (39:32).
    pub lba_mid_exp: u8,
    /// LBA extended byte 5 (47:40).
    pub lba_high_exp: u8,
    /// Reserved byte.
    pub reserved1: u8,
    /// Sector Count low byte.
    pub count_low: u8,
    /// Sector Count high byte.
    pub count_high: u8,
    /// Reserved bytes.
    pub reserved2: [u8; 6],
}

impl FisRegD2H {
    /// Returns `true` if the device signaled an error in the status register.
    #[must_use]
    pub const fn has_error(&self) -> bool {
        (self.status & 0x01) != 0
    }

    /// Returns `true` if the device is busy.
    #[must_use]
    pub const fn is_busy(&self) -> bool {
        (self.status & 0x80) != 0
    }
}

/// Physical Region Descriptor Table Entry (`AhciPrdtEntry`, 16 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct AhciPrdtEntry {
    /// Data Base Address (low 32 bits, must be word-aligned).
    pub dba: u32,
    /// Data Base Address Upper (high 32 bits).
    pub dbau: u32,
    /// Reserved (must be 0).
    pub reserved: u32,
    /// Data Byte Count (bits 21:0, 0-based: 0 = 1 byte, 4 MiB max) and IOC (bit 31).
    pub dbc_ioc: u32,
}

impl AhciPrdtEntry {
    /// Interrupt on completion flag (`IOC`, bit 31).
    pub const IOC: u32 = 1 << 31;
    /// Maximum byte count representable by a single PRDT entry (4 MiB).
    pub const MAX_BYTES: usize = 4 * 1024 * 1024;

    /// Creates a new PRDT entry with physical address, byte count, and completion interrupt.
    #[must_use]
    pub const fn new(physical_address: u64, byte_count: u32, ioc: bool) -> Self {
        let count_field = if byte_count > 0 {
            (byte_count - 1) & 0x003F_FFFF
        } else {
            0
        };
        let flags = if ioc { Self::IOC } else { 0 };
        Self {
            dba: (physical_address & 0xFFFF_FFFF) as u32,
            dbau: ((physical_address >> 32) & 0xFFFF_FFFF) as u32,
            reserved: 0,
            dbc_ioc: count_field | flags,
        }
    }

    /// Returns the physical buffer base address.
    #[must_use]
    pub const fn physical_address(&self) -> u64 {
        (self.dba as u64) | ((self.dbau as u64) << 32)
    }

    /// Returns the data byte count for this entry.
    #[must_use]
    pub const fn byte_count(&self) -> u32 {
        (self.dbc_ioc & 0x003F_FFFF) + 1
    }

    /// Returns `true` if Interrupt On Completion (`IOC`) is enabled.
    #[must_use]
    pub const fn is_ioc(&self) -> bool {
        (self.dbc_ioc & Self::IOC) != 0
    }
}

/// AHCI Command Header (`AhciCommandHeader`, 32 bytes per command slot).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct AhciCommandHeader {
    /// Command options (CFL, A, W, P, R, B, C, PMP) and PRDTL (PRDT length in entries).
    pub flags_prdtl: u32,
    /// Physical Region Descriptor Byte Count transferred.
    pub prdbc: u32,
    /// Command Table Descriptor Base Address (low 32 bits, 128 bytes aligned).
    pub ctba: u32,
    /// Command Table Descriptor Base Address Upper (high 32 bits).
    pub ctbau: u32,
    /// Reserved doublewords (16 bytes).
    pub reserved: [u32; 4],
}

impl AhciCommandHeader {
    /// Command FIS Length mask (bits 4:0, in doublewords: 2..16).
    pub const CFL_MASK: u32 = 0x1F;
    /// ATAPI command (`A`, bit 5).
    pub const ATAPI: u32 = 1 << 5;
    /// Write direction (`W`, bit 6): 1 = Write (H2D), 0 = Read (D2H).
    pub const WRITE: u32 = 1 << 6;
    /// Prefetchable (`P`, bit 7).
    pub const PREFETCHABLE: u32 = 1 << 7;
    /// Reset (`R`, bit 8).
    pub const RESET: u32 = 1 << 8;
    /// BIST (`B`, bit 9).
    pub const BIST: u32 = 1 << 9;
    /// Clear Busy upon `R_OK` (`C`, bit 10).
    pub const CLEAR_BUSY: u32 = 1 << 10;

    /// Configures the command header with command table address, FIS dword length, PRDT length, and write direction.
    pub fn setup(
        &mut self,
        cmd_table_phys: u64,
        fis_dwords: u8,
        prdt_len: u16,
        is_write: bool,
        is_atapi: bool,
    ) {
        let mut flags = u32::from(fis_dwords) & Self::CFL_MASK;
        if is_write {
            flags |= Self::WRITE;
        }
        if is_atapi {
            flags |= Self::ATAPI;
        }
        self.flags_prdtl = flags | (u32::from(prdt_len) << 16);
        self.prdbc = 0;
        self.ctba = (cmd_table_phys & 0xFFFF_FFFF) as u32;
        self.ctbau = ((cmd_table_phys >> 32) & 0xFFFF_FFFF) as u32;
        self.reserved = [0; 4];
    }

    /// Returns the number of PRDT entries configured in this header.
    #[must_use]
    pub const fn prdt_length(&self) -> u16 {
        ((self.flags_prdtl >> 16) & 0xFFFF) as u16
    }

    /// Returns whether the command represents a write operation.
    #[must_use]
    pub const fn is_write(&self) -> bool {
        (self.flags_prdtl & Self::WRITE) != 0
    }
}

/// AHCI Received FIS structure (`AhciReceivedFis`, 256 bytes, 256-byte aligned).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C, align(256))]
pub struct AhciReceivedFis {
    /// DMA Setup FIS buffer (offset 0x00, 28 bytes).
    pub dsfis: [u8; 28],
    /// Reserved padding (offset 0x1C, 4 bytes).
    pub pad1: [u8; 4],
    /// PIO Setup FIS buffer (offset 0x20, 20 bytes).
    pub psfis: [u8; 20],
    /// Reserved padding (offset 0x34, 12 bytes).
    pub pad2: [u8; 12],
    /// Device to Host Register FIS buffer (offset 0x40, 20 bytes).
    pub rfis: [u8; 20],
    /// Reserved padding (offset 0x54, 4 bytes).
    pub pad3: [u8; 4],
    /// Set Device Bits FIS buffer (offset 0x58, 8 bytes).
    pub sdbfis: [u8; 8],
    /// Unknown FIS buffer (offset 0x60, 64 bytes).
    pub ufis: [u8; 64],
    /// Reserved trailing bytes (offset 0xA0, 96 bytes).
    pub reserved: [u8; 96],
}

impl Default for AhciReceivedFis {
    fn default() -> Self {
        Self {
            dsfis: [0; 28],
            pad1: [0; 4],
            psfis: [0; 20],
            pad2: [0; 12],
            rfis: [0; 20],
            pad3: [0; 4],
            sdbfis: [0; 8],
            ufis: [0; 64],
            reserved: [0; 96],
        }
    }
}

/// High-level AHCI Port Controller MMIO accessor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AhciPort {
    port_base: usize,
}

impl AhciPort {
    /// Creates an AHCI Port accessor from the base address of the port register window.
    #[must_use]
    pub const fn new(port_base: usize) -> Self {
        Self { port_base }
    }

    /// Reads the Port Command and Status register (`PxCMD`).
    ///
    /// # Safety
    /// Base address must be a valid mapped port window.
    #[must_use]
    pub unsafe fn read_cmd(&self) -> u32 {
        unsafe { read_u32(self.port_base + AHCI_PORT_CMD) }
    }

    /// Writes the Port Command and Status register (`PxCMD`).
    ///
    /// # Safety
    /// Base address must be a valid mapped port window.
    pub unsafe fn write_cmd(&self, val: u32) {
        unsafe { write_u32(self.port_base + AHCI_PORT_CMD, val) };
    }

    /// Reads the Port Task File Data register (`PxTFD`).
    ///
    /// # Safety
    /// Base address must be a valid mapped port window.
    #[must_use]
    pub unsafe fn read_tfd(&self) -> u32 {
        unsafe { read_u32(self.port_base + AHCI_PORT_TFD) }
    }

    /// Reads the Port Signature register (`PxSIG`).
    ///
    /// # Safety
    /// Base address must be a valid mapped port window.
    #[must_use]
    pub unsafe fn read_sig(&self) -> u32 {
        unsafe { read_u32(self.port_base + AHCI_PORT_SIG) }
    }

    /// Reads the Port Serial ATA Status register (`PxSSTS`).
    ///
    /// # Safety
    /// Base address must be a valid mapped port window.
    #[must_use]
    pub unsafe fn read_ssts(&self) -> u32 {
        unsafe { read_u32(self.port_base + AHCI_PORT_SSTS) }
    }

    /// Checks if a physical device is present on the port.
    ///
    /// # Safety
    /// Base address must be a valid mapped port window.
    #[must_use]
    pub unsafe fn is_device_present(&self) -> bool {
        let ssts = unsafe { self.read_ssts() };
        (ssts & AHCI_PORT_SSTS_DET_MASK) == AHCI_PORT_SSTS_DET_PRESENT
    }

    /// Sets the command list base physical address (1 KiB aligned).
    ///
    /// # Safety
    /// Base address must be a valid mapped port window and port command engine must be stopped.
    #[allow(clippy::cast_possible_truncation)]
    pub unsafe fn set_command_list_address(&self, phys: u64) {
        unsafe {
            write_u32(self.port_base + AHCI_PORT_CLB, (phys & 0xFFFF_FFFF) as u32);
            write_u32(
                self.port_base + AHCI_PORT_CLBU,
                ((phys >> 32) & 0xFFFF_FFFF) as u32,
            );
        }
    }

    /// Sets the FIS receive buffer physical address (256-byte aligned).
    ///
    /// # Safety
    /// Base address must be a valid mapped port window and FIS receive engine must be stopped.
    #[allow(clippy::cast_possible_truncation)]
    pub unsafe fn set_fis_address(&self, phys: u64) {
        unsafe {
            write_u32(self.port_base + AHCI_PORT_FB, (phys & 0xFFFF_FFFF) as u32);
            write_u32(
                self.port_base + AHCI_PORT_FBU,
                ((phys >> 32) & 0xFFFF_FFFF) as u32,
            );
        }
    }

    /// Issues command on the specified slot (0..31).
    ///
    /// # Safety
    /// Base address must be a valid mapped port window and command slot must be configured.
    pub unsafe fn issue_command(&self, slot: u8) {
        if slot < AHCI_MAX_COMMAND_SLOTS {
            unsafe {
                write_u32(self.port_base + AHCI_PORT_CI, 1 << slot);
            }
        }
    }

    /// Checks whether command slot `slot` is currently busy / pending execution.
    ///
    /// # Safety
    /// Base address must be a valid mapped port window.
    #[must_use]
    pub unsafe fn is_command_pending(&self, slot: u8) -> bool {
        if slot < AHCI_MAX_COMMAND_SLOTS {
            let ci = unsafe { read_u32(self.port_base + AHCI_PORT_CI) };
            (ci & (1 << slot)) != 0
        } else {
            false
        }
    }
}
