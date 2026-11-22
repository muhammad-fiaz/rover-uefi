//! # Open Host Controller Interface (OHCI)
//!
//! Complete definitions for the Open Host Controller Interface (OHCI 1.0a)
//! specification, covering operational MMIO registers, the Host Controller
//! Communications Area (HCCA), Endpoint Descriptors (ED), and General Transfer
//! Descriptors (GTD).

use crate::arch::common::mmio::{read_u32, write_u32};

// OHCI MMIO Operational Register Offsets
/// Host Controller Revision (`HcRevision`).
pub const OHCI_REVISION: usize = 0x00;
/// Host Controller Control (`HcControl`).
pub const OHCI_CONTROL: usize = 0x04;
/// Host Controller Command Status (`HcCommandStatus`).
pub const OHCI_COMMAND_STATUS: usize = 0x08;
/// Host Controller Interrupt Status (`HcInterruptStatus`).
pub const OHCI_INTERRUPT_STATUS: usize = 0x0C;
/// Host Controller Interrupt Enable (`HcInterruptEnable`).
pub const OHCI_INTERRUPT_ENABLE: usize = 0x10;
/// Host Controller Interrupt Disable (`HcInterruptDisable`).
pub const OHCI_INTERRUPT_DISABLE: usize = 0x14;
/// Host Controller Communications Area Base Address (`HcHCCA`, 256-byte aligned).
pub const OHCI_HCCA: usize = 0x18;
/// Host Controller Period Current ED (`HcPeriodCurrentED`).
pub const OHCI_PERIOD_CURRENT_ED: usize = 0x1C;
/// Host Controller Control Head ED (`HcControlHeadED`).
pub const OHCI_CONTROL_HEAD_ED: usize = 0x20;
/// Host Controller Control Current ED (`HcControlCurrentED`).
pub const OHCI_CONTROL_CURRENT_ED: usize = 0x24;
/// Host Controller Bulk Head ED (`HcBulkHeadED`).
pub const OHCI_BULK_HEAD_ED: usize = 0x28;
/// Host Controller Bulk Current ED (`HcBulkCurrentED`).
pub const OHCI_BULK_CURRENT_ED: usize = 0x2C;
/// Host Controller Done Head (`HcDoneHead`).
pub const OHCI_DONE_HEAD: usize = 0x30;
/// Host Controller Frame Interval (`HcFmInterval`).
pub const OHCI_FM_INTERVAL: usize = 0x34;
/// Host Controller Frame Remaining (`HcFmRemaining`).
pub const OHCI_FM_REMAINING: usize = 0x38;
/// Host Controller Frame Number (`HcFmNumber`).
pub const OHCI_FM_NUMBER: usize = 0x3C;
/// Host Controller Periodic Start (`HcPeriodicStart`).
pub const OHCI_PERIODIC_START: usize = 0x40;
/// Host Controller Low-Speed Threshold (`HcLSThreshold`).
pub const OHCI_LS_THRESHOLD: usize = 0x44;
/// Root Hub Descriptor A (`HcRhDescriptorA`).
pub const OHCI_RH_DESCRIPTOR_A: usize = 0x48;
/// Root Hub Descriptor B (`HcRhDescriptorB`).
pub const OHCI_RH_DESCRIPTOR_B: usize = 0x4C;
/// Root Hub Status (`HcRhStatus`).
pub const OHCI_RH_STATUS: usize = 0x50;
/// Root Hub Port Status Base (`HcRhPortStatus[1..n]`).
pub const OHCI_RH_PORT_STATUS_BASE: usize = 0x54;

// HcControl Bits
/// Periodic list enable (`PLE`, bit 2).
pub const OHCI_CTRL_PERIODIC_LIST_ENABLE: u32 = 1 << 2;
/// Isochronous enable (`IE`, bit 3).
pub const OHCI_CTRL_ISOCHRONOUS_ENABLE: u32 = 1 << 3;
/// Control list enable (`CLE`, bit 4).
pub const OHCI_CTRL_CONTROL_LIST_ENABLE: u32 = 1 << 4;
/// Bulk list enable (`BLE`, bit 5).
pub const OHCI_CTRL_BULK_LIST_ENABLE: u32 = 1 << 5;
/// Host controller functional state mask (`HCFS`, bits 7:6).
pub const OHCI_CTRL_HCFS_MASK: u32 = 0x03 << 6;
/// HCFS: USB Reset state (`0b00`).
pub const OHCI_CTRL_HCFS_RESET: u32 = 0x00 << 6;
/// HCFS: USB Operational state (`0b10`).
pub const OHCI_CTRL_HCFS_OPERATIONAL: u32 = 0x02 << 6;
/// HCFS: USB Suspend state (`0b11`).
pub const OHCI_CTRL_HCFS_SUSPEND: u32 = 0x03 << 6;

// HcCommandStatus Bits
/// Host controller reset (`HCR`, bit 0).
pub const OHCI_CMD_HC_RESET: u32 = 1 << 0;
/// Control list filled (`CLF`, bit 1).
pub const OHCI_CMD_CONTROL_LIST_FILLED: u32 = 1 << 1;
/// Bulk list filled (`BLF`, bit 2).
pub const OHCI_CMD_BULK_LIST_FILLED: u32 = 1 << 2;

// HcInterruptStatus / Enable Bits
/// Scheduling Overrun (`SO`, bit 0).
pub const OHCI_INTR_SCHEDULING_OVERRUN: u32 = 1 << 0;
/// Writeback Done Head (`WDH`, bit 1).
pub const OHCI_INTR_WRITEBACK_DONE_HEAD: u32 = 1 << 1;
/// Start of Frame (`SF`, bit 2).
pub const OHCI_INTR_START_OF_FRAME: u32 = 1 << 2;
/// Resume Detected (`RD`, bit 3).
pub const OHCI_INTR_RESUME_DETECTED: u32 = 1 << 3;
/// Unrecoverable Error (`UE`, bit 4).
pub const OHCI_INTR_UNRECOVERABLE_ERROR: u32 = 1 << 4;
/// Root Hub Status Change (`RHSC`, bit 6).
pub const OHCI_INTR_ROOT_HUB_STATUS_CHANGE: u32 = 1 << 6;
/// Master Interrupt Enable (`MIE`, bit 31).
pub const OHCI_INTR_MASTER_ENABLE: u32 = 1 << 31;

// Direction Encodings
/// Direction: Determined by TD (bits 12:11 = 0b00).
pub const OHCI_DIR_FROM_TD: u32 = 0b00 << 11;
/// Direction: OUT to endpoint (bits 12:11 = 0b01).
pub const OHCI_DIR_OUT: u32 = 0b01 << 11;
/// Direction: IN from endpoint (bits 12:11 = 0b10).
pub const OHCI_DIR_IN: u32 = 0b10 << 11;

// Packet PID Encodings in GTD
/// GTD PID SETUP (bits 20:19 = 0b00).
pub const OHCI_GTD_PID_SETUP: u32 = 0b00 << 19;
/// GTD PID OUT (bits 20:19 = 0b01).
pub const OHCI_GTD_PID_OUT: u32 = 0b01 << 19;
/// GTD PID IN (bits 20:19 = 0b10).
pub const OHCI_GTD_PID_IN: u32 = 0b10 << 19;

// Condition Codes
/// Condition code: No Error (`0x0`).
pub const OHCI_CC_NO_ERROR: u8 = 0x0;
/// Condition code: CRC Error (`0x1`).
pub const OHCI_CC_CRC_ERROR: u8 = 0x1;
/// Condition code: Bit Stuffing (`0x2`).
pub const OHCI_CC_BIT_STUFFING: u8 = 0x2;
/// Condition code: Data Buffer Overrun (`0x8`).
pub const OHCI_CC_DATA_OVERRUN: u8 = 0x8;
/// Condition code: Endpoint Stalled (`0x4`).
pub const OHCI_CC_STALLED: u8 = 0x4;
/// Condition code: Device Not Responding (`0x5`).
pub const OHCI_CC_DEVICE_NOT_RESPONDING: u8 = 0x5;

/// Host Controller Communications Area (`OhciHcca`, 256 bytes, 256-byte aligned).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C, align(256))]
pub struct OhciHcca {
    /// 32 physical pointers to periodic interrupt Endpoint Descriptors.
    pub interrupt_table: [u32; 32],
    /// Current 16-bit frame number counter updated every 1 ms.
    pub frame_number: u16,
    /// Reserved alignment padding.
    pub pad1: u16,
    /// Physical pointer to the head of the done list written by the controller.
    pub done_head: u32,
    /// Reserved trailing bytes.
    pub reserved: [u8; 116],
}

impl Default for OhciHcca {
    fn default() -> Self {
        Self {
            interrupt_table: [0; 32],
            frame_number: 0,
            pad1: 0,
            done_head: 0,
            reserved: [0; 116],
        }
    }
}

/// OHCI Endpoint Descriptor (`OhciEd`, 16 bytes, 16-byte aligned).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C, align(16))]
pub struct OhciEd {
    /// Control flags: Function Address, Endpoint Number, Direction, Speed, Skip, Format, MPS.
    pub flags: u32,
    /// Physical address pointer to the tail of the transfer descriptor queue.
    pub tail_ptr: u32,
    /// Physical address pointer to the head of the queue (bit 0: Halted, bit 1: Toggle carry).
    pub head_ptr: u32,
    /// Physical address pointer to the next Endpoint Descriptor in the list.
    pub next_ed: u32,
}

/// Configuration parameters for an OHCI Endpoint Descriptor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OhciEdConfig {
    /// Function address (0..127).
    pub func_addr: u8,
    /// Endpoint number (0..15).
    pub endpoint: u8,
    /// Direction (`OHCI_DIR_*`).
    pub direction: u32,
    /// Whether device is low speed.
    pub is_low_speed: bool,
    /// Maximum packet size in bytes.
    pub max_packet_size: u16,
    /// Physical pointer to TD queue head.
    pub td_head_phys: u32,
    /// Physical pointer to TD queue tail.
    pub td_tail_phys: u32,
}

impl OhciEd {
    /// Skip flag (bit 14): instructs host controller to ignore this ED.
    pub const SKIP: u32 = 1 << 14;
    /// Low-speed device flag (bit 13).
    pub const LOW_SPEED: u32 = 1 << 13;
    /// Queue halted bit in `head_ptr` (bit 0).
    pub const HEAD_HALTED: u32 = 1 << 0;

    /// Configures the endpoint descriptor.
    pub fn setup(&mut self, config: &OhciEdConfig) {
        let mut flags = u32::from(config.func_addr & 0x7F);
        flags |= (u32::from(config.endpoint & 0x0F)) << 7;
        flags |= config.direction & (0b11 << 11);
        if config.is_low_speed {
            flags |= Self::LOW_SPEED;
        }
        flags |= (u32::from(config.max_packet_size & 0x7FF)) << 16;

        self.flags = flags;
        self.head_ptr = config.td_head_phys & 0xFFFF_FFF0;
        self.tail_ptr = config.td_tail_phys & 0xFFFF_FFF0;
        self.next_ed = 0;
    }

    /// Sets the horizontal link pointer to the next ED.
    pub fn set_next(&mut self, next_ed_phys: u32) {
        self.next_ed = next_ed_phys & 0xFFFF_FFF0;
    }

    /// Returns `true` if the endpoint queue is halted due to error.
    #[must_use]
    pub const fn is_halted(&self) -> bool {
        (self.head_ptr & Self::HEAD_HALTED) != 0
    }
}

/// OHCI General Transfer Descriptor (`OhciGtd`, 16 bytes, 16-byte aligned).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C, align(16))]
pub struct OhciGtd {
    /// Transfer options, PID, delay interrupt, toggle, and condition code.
    pub flags: u32,
    /// Physical buffer address of the current byte to transfer.
    pub current_buffer_ptr: u32,
    /// Physical address pointer to the next Transfer Descriptor.
    pub next_td: u32,
    /// Physical buffer address of the last byte in the buffer.
    pub buffer_end: u32,
}

impl OhciGtd {
    /// Buffer rounding bit (bit 18): allows short packets without condition code error.
    pub const BUFFER_ROUNDING: u32 = 1 << 18;
    /// Data toggle: DATA0 (bits 25:24 = 0b10).
    pub const TOGGLE_DATA0: u32 = 0b10 << 24;
    /// Data toggle: DATA1 (bits 25:24 = 0b11).
    pub const TOGGLE_DATA1: u32 = 0b11 << 24;

    /// Configures the general transfer descriptor.
    #[allow(clippy::cast_possible_truncation)]
    pub fn setup(
        &mut self,
        pid: u32,
        buffer_phys: u32,
        buffer_len: usize,
        toggle: u32,
        buffer_rounding: bool,
    ) {
        let mut flags = pid & (0b11 << 19);
        flags |= toggle & (0b11 << 24);
        if buffer_rounding {
            flags |= Self::BUFFER_ROUNDING;
        }
        // Set condition code to Not Accessed (0xF)
        flags |= 0x0F << 28;

        self.flags = flags;
        if buffer_len > 0 {
            self.current_buffer_ptr = buffer_phys;
            self.buffer_end = buffer_phys + (buffer_len as u32) - 1;
        } else {
            self.current_buffer_ptr = 0;
            self.buffer_end = 0;
        }
        self.next_td = 0;
    }

    /// Sets the physical link pointer to the next TD.
    pub fn set_next(&mut self, next_td_phys: u32) {
        self.next_td = next_td_phys & 0xFFFF_FFF0;
    }

    /// Returns the completion condition code (`CC`, bits 31:28).
    #[must_use]
    pub const fn condition_code(&self) -> u8 {
        ((self.flags >> 28) & 0x0F) as u8
    }

    /// Returns `true` if the TD completed without errors (`OHCI_CC_NO_ERROR`).
    #[must_use]
    pub const fn is_success(&self) -> bool {
        self.condition_code() == OHCI_CC_NO_ERROR
    }
}

/// High-level OHCI Controller MMIO accessor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OhciController {
    base_address: usize,
}

impl OhciController {
    /// Creates an OHCI Controller MMIO wrapper.
    #[must_use]
    pub const fn new(base_address: usize) -> Self {
        Self { base_address }
    }

    /// Reads the `HcControl` register.
    ///
    /// # Safety
    /// Base address must be a valid mapped OHCI register window.
    #[must_use]
    pub unsafe fn read_control(&self) -> u32 {
        unsafe { read_u32(self.base_address + OHCI_CONTROL) }
    }

    /// Writes the `HcControl` register.
    ///
    /// # Safety
    /// Base address must be a valid mapped OHCI register window.
    pub unsafe fn write_control(&self, val: u32) {
        unsafe { write_u32(self.base_address + OHCI_CONTROL, val) };
    }

    /// Reads the `HcCommandStatus` register.
    ///
    /// # Safety
    /// Base address must be a valid mapped OHCI register window.
    #[must_use]
    pub unsafe fn read_command_status(&self) -> u32 {
        unsafe { read_u32(self.base_address + OHCI_COMMAND_STATUS) }
    }

    /// Sets the physical base address of the HCCA block (256-byte aligned).
    ///
    /// # Safety
    /// Base address must be a valid mapped OHCI register window.
    pub unsafe fn set_hcca_address(&self, hcca_phys: u32) {
        unsafe { write_u32(self.base_address + OHCI_HCCA, hcca_phys & 0xFFFF_FF00) };
    }

    /// Sets the physical base address of the Control Head ED.
    ///
    /// # Safety
    /// Base address must be a valid mapped OHCI register window.
    pub unsafe fn set_control_head(&self, ed_phys: u32) {
        unsafe {
            write_u32(
                self.base_address + OHCI_CONTROL_HEAD_ED,
                ed_phys & 0xFFFF_FFF0,
            );
        };
    }

    /// Sets the physical base address of the Bulk Head ED.
    ///
    /// # Safety
    /// Base address must be a valid mapped OHCI register window.
    pub unsafe fn set_bulk_head(&self, ed_phys: u32) {
        unsafe { write_u32(self.base_address + OHCI_BULK_HEAD_ED, ed_phys & 0xFFFF_FFF0) };
    }
}
