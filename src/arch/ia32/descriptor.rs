//! # IA-32 Segment Descriptors and Task State Segment
//!
//! Segment selectors, GDT/LDT descriptors, IDT gate descriptors,
//! and 32-bit Task State Segment (`Tss32`) for IA-32 firmware and execution contexts.

/// 32-bit Task State Segment (`TSS32`) structure (104 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C, packed)]
pub struct TaskStateSegment32 {
    /// Previous task link (high 16 bits reserved).
    pub link: u32,
    /// Ring 0 stack pointer.
    pub esp0: u32,
    /// Ring 0 stack segment selector (high 16 bits reserved).
    pub ss0: u32,
    /// Ring 1 stack pointer.
    pub esp1: u32,
    /// Ring 1 stack segment selector (high 16 bits reserved).
    pub ss1: u32,
    /// Ring 2 stack pointer.
    pub esp2: u32,
    /// Ring 2 stack segment selector (high 16 bits reserved).
    pub ss2: u32,
    /// Page Directory Base Register (`CR3`).
    pub cr3: u32,
    /// Instruction pointer.
    pub eip: u32,
    /// Processor status flags.
    pub eflags: u32,
    /// General register EAX.
    pub eax: u32,
    /// General register ECX.
    pub ecx: u32,
    /// General register EDX.
    pub edx: u32,
    /// General register EBX.
    pub ebx: u32,
    /// Stack pointer ESP.
    pub esp: u32,
    /// Base pointer EBP.
    pub ebp: u32,
    /// Source index ESI.
    pub esi: u32,
    /// Destination index EDI.
    pub edi: u32,
    /// ES selector (high 16 bits reserved).
    pub es: u32,
    /// CS selector (high 16 bits reserved).
    pub cs: u32,
    /// SS selector (high 16 bits reserved).
    pub ss: u32,
    /// DS selector (high 16 bits reserved).
    pub ds: u32,
    /// FS selector (high 16 bits reserved).
    pub fs: u32,
    /// GS selector (high 16 bits reserved).
    pub gs: u32,
    /// LDT segment selector (high 16 bits reserved).
    pub ldt: u32,
    /// Trap bit (bit 0) and I/O Map Base Address (bits 31:16).
    pub iomap_base: u32,
}

/// IA-32 8-byte Segment Descriptor (GDT/LDT).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct SegmentDescriptor32 {
    /// Low doubleword: Limit[15:0] and Base[15:0].
    pub raw_low: u32,
    /// High doubleword: Base[23:16], Access Byte, Limit[19:16] & Flags, Base[31:24].
    pub raw_high: u32,
}

impl SegmentDescriptor32 {
    /// Present bit (bit 47).
    pub const PRESENT: u32 = 1 << 15;
    /// Privilege Level Ring 0.
    pub const DPL_RING0: u32 = 0 << 13;
    /// Privilege Level Ring 3.
    pub const DPL_RING3: u32 = 3 << 13;
    /// Code or Data segment descriptor (bit 44).
    pub const CODE_OR_DATA: u32 = 1 << 12;
    /// Executable (Code) segment (bit 43).
    pub const EXECUTABLE: u32 = 1 << 11;
    /// Writable data or Readable code (bit 41).
    pub const READ_WRITE: u32 = 1 << 9;
    /// Accessed bit (bit 40).
    pub const ACCESSED: u32 = 1 << 8;
    /// 32-bit default operation size / protected mode (bit 54).
    pub const SIZE_32BIT: u32 = 1 << 22;
    /// 4 KiB Granularity (bit 55).
    pub const GRANULARITY_4K: u32 = 1 << 23;

    /// Creates a 32-bit flat segment descriptor spanning 0..4 GiB.
    #[must_use]
    pub const fn new_flat_32(executable: bool, writable: bool, ring3: bool) -> Self {
        let mut access = Self::PRESENT | Self::CODE_OR_DATA | Self::ACCESSED;
        if executable {
            access |= Self::EXECUTABLE;
        }
        if writable {
            access |= Self::READ_WRITE;
        }
        if ring3 {
            access |= Self::DPL_RING3;
        }
        let flags = Self::SIZE_32BIT | Self::GRANULARITY_4K;
        // Limit is 0xFFFFF (4 GiB with 4K granularity). Base is 0.
        let raw_low = 0x0000_FFFF;
        let raw_high = 0x00CF_0000 | access | (flags & 0x00F0_0000);
        Self { raw_low, raw_high }
    }
}

/// IA-32 8-byte Gate Descriptor (Interrupt, Trap, or Task gate).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct GateDescriptor32 {
    /// Handler offset bits 15:0.
    pub offset_low: u16,
    /// Target segment selector.
    pub selector: u16,
    /// Reserved bits (must be zero).
    pub reserved: u8,
    /// Gate type and attribute flags (Present, DPL, Gate Type).
    pub flags: u8,
    /// Handler offset bits 31:16.
    pub offset_high: u16,
}

impl GateDescriptor32 {
    /// 32-bit Interrupt Gate type (0xE).
    pub const TYPE_INTERRUPT_GATE: u8 = 0x0E;
    /// 32-bit Trap Gate type (0xF).
    pub const TYPE_TRAP_GATE: u8 = 0x0F;
    /// Task Gate type (0x5).
    pub const TYPE_TASK_GATE: u8 = 0x05;
    /// Gate Present bit (bit 7).
    pub const PRESENT: u8 = 0x80;

    /// Creates a 32-bit Interrupt Gate descriptor.
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub const fn new_interrupt_gate(selector: u16, offset: u32, dpl: u8) -> Self {
        let flags = Self::PRESENT | ((dpl & 0x03) << 5) | Self::TYPE_INTERRUPT_GATE;
        Self {
            offset_low: (offset & 0xFFFF) as u16,
            selector,
            reserved: 0,
            flags,
            offset_high: ((offset >> 16) & 0xFFFF) as u16,
        }
    }

    /// Creates a 32-bit Trap Gate descriptor.
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub const fn new_trap_gate(selector: u16, offset: u32, dpl: u8) -> Self {
        let flags = Self::PRESENT | ((dpl & 0x03) << 5) | Self::TYPE_TRAP_GATE;
        Self {
            offset_low: (offset & 0xFFFF) as u16,
            selector,
            reserved: 0,
            flags,
            offset_high: ((offset >> 16) & 0xFFFF) as u16,
        }
    }

    /// Returns the 32-bit target handler offset.
    #[must_use]
    #[allow(clippy::cast_lossless)]
    pub const fn offset(&self) -> u32 {
        (self.offset_low as u32) | ((self.offset_high as u32) << 16)
    }

    /// Returns whether the gate is marked present.
    #[must_use]
    pub const fn is_present(&self) -> bool {
        (self.flags & Self::PRESENT) != 0
    }
}
