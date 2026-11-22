//! # Universal Host Controller Interface (UHCI)
//!
//! Complete definitions for the Intel Universal Host Controller Interface (UHCI 1.1)
//! specification, covering I/O register layouts, Frame List pointers, Transfer Descriptors (TD),
//! Queue Heads (QH), and packet token encodings.

/// Typical I/O space size for a UHCI controller (32 bytes).
pub const UHCI_IO_SPACE_SIZE: usize = 0x20;
/// Number of entries in the UHCI Frame List (1024 frames, each 1 ms).
pub const UHCI_FRAME_LIST_ENTRIES: usize = 1024;
/// Required alignment for the Frame List (4 KiB).
pub const UHCI_FRAME_LIST_ALIGNMENT: usize = 4096;

// I/O Register Offsets
/// USB Command register (`USBCMD`, 16-bit).
pub const UHCI_USBCMD: u16 = 0x00;
/// USB Status register (`USBSTS`, 16-bit).
pub const UHCI_USBSTS: u16 = 0x02;
/// USB Interrupt Enable register (`USBINTR`, 16-bit).
pub const UHCI_USBINTR: u16 = 0x04;
/// Frame Number register (`FRNUM`, 16-bit).
pub const UHCI_FRNUM: u16 = 0x06;
/// Frame List Base Address register (`FRBASEADD`, 32-bit).
pub const UHCI_FRBASEADD: u16 = 0x08;
/// Start of Frame Modify register (`SOFMOD`, 8-bit).
pub const UHCI_SOFMOD: u16 = 0x0C;
/// Port 1 Status and Control register (`PORTSC1`, 16-bit).
pub const UHCI_PORTSC1: u16 = 0x10;
/// Port 2 Status and Control register (`PORTSC2`, 16-bit).
pub const UHCI_PORTSC2: u16 = 0x12;

// USBCMD Register Bits
/// Run/Stop (`RS`, bit 0).
pub const UHCI_CMD_RUN_STOP: u16 = 1 << 0;
/// Host Controller Reset (`HCRESET`, bit 1).
pub const UHCI_CMD_HC_RESET: u16 = 1 << 1;
/// Global Reset (`GRESET`, bit 2).
pub const UHCI_CMD_GLOBAL_RESET: u16 = 1 << 2;
/// Enter Global Suspend Mode (`EGSM`, bit 3).
pub const UHCI_CMD_GLOBAL_SUSPEND: u16 = 1 << 3;
/// Force Global Resume (`FGR`, bit 4).
pub const UHCI_CMD_GLOBAL_RESUME: u16 = 1 << 4;
/// Configure Flag (`CF`, bit 6).
pub const UHCI_CMD_CONFIG_FLAG: u16 = 1 << 6;
/// Max Packet size (bit 7: 0 = 32 bytes, 1 = 64 bytes).
pub const UHCI_CMD_MAX_PACKET_64: u16 = 1 << 7;

// USBSTS Register Bits
/// USB Interrupt (`USBINT`, bit 0).
pub const UHCI_STS_USB_INT: u16 = 1 << 0;
/// USB Error Interrupt (`ERROR`, bit 1).
pub const UHCI_STS_ERROR_INT: u16 = 1 << 1;
/// Resume Detect (`RD`, bit 2).
pub const UHCI_STS_RESUME_DETECT: u16 = 1 << 2;
/// Host System Error (`HSE`, bit 3).
pub const UHCI_STS_HOST_SYS_ERROR: u16 = 1 << 3;
/// Host Controller Process Error (`HCPE`, bit 4).
pub const UHCI_STS_HC_PROCESS_ERROR: u16 = 1 << 4;
/// Host Controller Halted (`HCH`, bit 5).
pub const UHCI_STS_HC_HALTED: u16 = 1 << 5;

// PORTSC Register Bits
/// Current Connect Status (`CCS`, bit 0).
pub const UHCI_PORT_CONNECTED: u16 = 1 << 0;
/// Connect Status Change (`CSC`, bit 1).
pub const UHCI_PORT_CONNECT_CHANGE: u16 = 1 << 1;
/// Port Enable (`PE`, bit 2).
pub const UHCI_PORT_ENABLE: u16 = 1 << 2;
/// Port Enable/Disable Change (`PEC`, bit 3).
pub const UHCI_PORT_ENABLE_CHANGE: u16 = 1 << 3;
/// Low Speed Device Attached (`LSDA`, bit 8).
pub const UHCI_PORT_LOW_SPEED: u16 = 1 << 8;
/// Port Reset (`PR`, bit 9).
pub const UHCI_PORT_RESET: u16 = 1 << 9;
/// Port Suspend (`SUSP`, bit 12).
pub const UHCI_PORT_SUSPEND: u16 = 1 << 12;

// USB Packet ID (PID) Encodings
/// SETUP token packet ID (`0x2D`).
pub const UHCI_PID_SETUP: u8 = 0x2D;
/// IN token packet ID (`0x69`).
pub const UHCI_PID_IN: u8 = 0x69;
/// OUT token packet ID (`0xE1`).
pub const UHCI_PID_OUT: u8 = 0xE1;

/// Configuration parameters for a UHCI Transfer Descriptor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UhciTdConfig {
    /// Packet PID.
    pub pid: u8,
    /// USB device address (0..127).
    pub device_addr: u8,
    /// Endpoint number (0..15).
    pub endpoint: u8,
    /// Data toggle (false = DATA0, true = DATA1).
    pub data_toggle: bool,
    /// Buffer physical base address.
    pub buffer_phys: u32,
    /// Buffer length in bytes.
    pub buffer_len: usize,
    /// Whether device is low speed.
    pub is_low_speed: bool,
    /// Whether to raise Interrupt On Complete.
    pub ioc: bool,
}

/// UHCI Frame List Pointer (`UhciFrameListPointer`, 32-bit).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct UhciFrameListPointer(pub u32);

impl UhciFrameListPointer {
    /// Terminate bit (`T`, bit 0): 1 = empty/end of list, 0 = valid pointer.
    pub const TERMINATE: u32 = 1 << 0;
    /// Queue Head select bit (`Q`, bit 1): 1 = Queue Head (QH), 0 = Transfer Descriptor (TD).
    pub const QUEUE_HEAD: u32 = 1 << 1;

    /// Creates a terminated frame list pointer.
    #[must_use]
    pub const fn terminate() -> Self {
        Self(Self::TERMINATE)
    }

    /// Creates a pointer referencing a Transfer Descriptor (TD).
    #[must_use]
    pub const fn from_td(td_phys: u32) -> Self {
        Self(td_phys & 0xFFFF_FFF0)
    }

    /// Creates a pointer referencing a Queue Head (QH).
    #[must_use]
    pub const fn from_qh(qh_phys: u32) -> Self {
        Self((qh_phys & 0xFFFF_FFF0) | Self::QUEUE_HEAD)
    }

    /// Returns `true` if the terminate bit is set.
    #[must_use]
    pub const fn is_terminated(self) -> bool {
        (self.0 & Self::TERMINATE) != 0
    }

    /// Returns `true` if this pointer targets a Queue Head (QH).
    #[must_use]
    pub const fn is_queue_head(self) -> bool {
        (self.0 & Self::QUEUE_HEAD) != 0
    }

    /// Returns the 16-byte aligned physical address.
    #[must_use]
    pub const fn physical_address(self) -> u32 {
        self.0 & 0xFFFF_FFF0
    }
}

/// UHCI Transfer Descriptor (`UhciTd`, 32 bytes, 16-byte aligned).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C, align(16))]
pub struct UhciTd {
    /// Link pointer to the next TD or QH.
    pub link_ptr: u32,
    /// Control and status doubleword.
    pub status: u32,
    /// Packet token doubleword.
    pub token: u32,
    /// Buffer physical address pointer.
    pub buffer_ptr: u32,
    /// Reserved software padding doublewords (16 bytes).
    pub sw_reserved: [u32; 4],
}

impl UhciTd {
    /// Status: Bitstuff error (bit 17).
    pub const STATUS_BITSTUFF_ERROR: u32 = 1 << 17;
    /// Status: CRC/Timeout error (bit 18).
    pub const STATUS_CRC_TIMEOUT: u32 = 1 << 18;
    /// Status: NAK received (bit 19).
    pub const STATUS_NAK: u32 = 1 << 19;
    /// Status: Babble detected (bit 20).
    pub const STATUS_BABBLE: u32 = 1 << 20;
    /// Status: Data buffer error (bit 21).
    pub const STATUS_BUFFER_ERROR: u32 = 1 << 21;
    /// Status: Endpoint stalled (bit 22).
    pub const STATUS_STALLED: u32 = 1 << 22;
    /// Status: TD is active and eligible for execution (bit 23).
    pub const STATUS_ACTIVE: u32 = 1 << 23;
    /// Status: Interrupt On Complete (`IOC`, bit 24).
    pub const STATUS_IOC: u32 = 1 << 24;
    /// Status: Low Speed Device (`LS`, bit 26).
    pub const STATUS_LOW_SPEED: u32 = 1 << 26;

    /// Configures the TD for a packet transfer.
    #[allow(clippy::cast_possible_truncation)]
    pub fn setup(&mut self, next_td_phys: Option<u32>, config: &UhciTdConfig) {
        self.link_ptr = match next_td_phys {
            Some(phys) => phys & 0xFFFF_FFF0,
            None => UhciFrameListPointer::TERMINATE,
        };

        let mut status = Self::STATUS_ACTIVE | (3 << 27); // 3 retries max
        if config.is_low_speed {
            status |= Self::STATUS_LOW_SPEED;
        }
        if config.ioc {
            status |= Self::STATUS_IOC;
        }
        self.status = status;

        let max_len_field = if config.buffer_len == 0 {
            0x7FF
        } else {
            ((config.buffer_len - 1) as u32) & 0x7FF
        };

        let mut token = u32::from(config.pid);
        token |= (u32::from(config.device_addr) & 0x7F) << 8;
        token |= (u32::from(config.endpoint) & 0x0F) << 15;
        if config.data_toggle {
            token |= 1 << 19;
        }
        token |= max_len_field << 21;
        self.token = token;

        self.buffer_ptr = config.buffer_phys;
        self.sw_reserved = [0; 4];
    }

    /// Returns `true` if the TD is marked active.
    #[must_use]
    pub const fn is_active(&self) -> bool {
        (self.status & Self::STATUS_ACTIVE) != 0
    }

    /// Returns `true` if the TD completed with a stall or hardware error.
    #[must_use]
    pub const fn has_error(&self) -> bool {
        (self.status
            & (Self::STATUS_STALLED
                | Self::STATUS_BABBLE
                | Self::STATUS_BUFFER_ERROR
                | Self::STATUS_CRC_TIMEOUT))
            != 0
    }

    /// Returns the actual number of bytes transferred.
    #[must_use]
    pub const fn actual_length(&self) -> usize {
        let raw = (self.status & 0x7FF) as usize;
        if raw == 0x7FF { 0 } else { raw + 1 }
    }
}

/// UHCI Queue Head (`UhciQh`, 16 bytes, 16-byte aligned).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C, align(16))]
pub struct UhciQh {
    /// Link pointer to the next Queue Head.
    pub head_link: u32,
    /// Element link pointer to the active TD or child QH.
    pub element_link: u32,
    /// Software padding.
    pub sw_reserved: [u32; 2],
}

impl UhciQh {
    /// Creates a new empty Queue Head.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            head_link: UhciFrameListPointer::TERMINATE,
            element_link: UhciFrameListPointer::TERMINATE,
            sw_reserved: [0; 2],
        }
    }

    /// Sets the horizontal link pointer to the next Queue Head.
    pub fn set_next_qh(&mut self, qh_phys: Option<u32>) {
        self.head_link = match qh_phys {
            Some(phys) => (phys & 0xFFFF_FFF0) | UhciFrameListPointer::QUEUE_HEAD,
            None => UhciFrameListPointer::TERMINATE,
        };
    }

    /// Sets the vertical element pointer to a Transfer Descriptor (TD).
    pub fn set_element_td(&mut self, td_phys: Option<u32>) {
        self.element_link = match td_phys {
            Some(phys) => phys & 0xFFFF_FFF0,
            None => UhciFrameListPointer::TERMINATE,
        };
    }
}
