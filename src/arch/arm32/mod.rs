//! # ARM 32-bit (ARMv7-A) Architecture
//!
//! Architectural registers, processor mode bits, exception contexts,
//! coprocessor registers, and memory management for 32-bit ARM firmware environments.

pub mod cache;
pub mod cp15;
pub mod mmu;

pub use cache::{
    ARM32_CACHE_LINE_SIZE, dmb, dsb, invalidate_data_cache_range, invalidate_instruction_cache,
    isb, writeback_data_cache_range, writeback_invalidate_data_cache_range,
};
pub use cp15::{
    Cpacr, Dacr, Sctlr, Ttbcr, read_sctlr, read_ttbr0, read_vbar, write_sctlr, write_ttbr0,
    write_vbar,
};
pub use mmu::{
    SectionDescriptor, SmallPageDescriptor, first_level_type, tlb_invalidate_all,
    tlb_invalidate_mva,
};

/// Processor execution mode bits in CPSR.
pub const CPSR_MODE_MASK: u32 = 0x0000_001F;
/// User execution mode.
pub const CPSR_MODE_USER: u32 = 0x10;
/// FIQ interrupt execution mode.
pub const CPSR_MODE_FIQ: u32 = 0x11;
/// IRQ interrupt execution mode.
pub const CPSR_MODE_IRQ: u32 = 0x12;
/// Supervisor (SVC) mode.
pub const CPSR_MODE_SUPERVISOR: u32 = 0x13;
/// Abort mode.
pub const CPSR_MODE_ABORT: u32 = 0x17;
/// Undefined instruction mode.
pub const CPSR_MODE_UNDEFINED: u32 = 0x1B;
/// System mode.
pub const CPSR_MODE_SYSTEM: u32 = 0x1F;

/// IRQ disable bit in CPSR (bit 7).
pub const CPSR_IRQ_DISABLED: u32 = 0x0000_0080;
/// FIQ disable bit in CPSR (bit 6).
pub const CPSR_FIQ_DISABLED: u32 = 0x0000_0040;
/// Thumb execution state bit in CPSR (bit 5).
pub const CPSR_THUMB_STATE: u32 = 0x0000_0020;

/// ARM exception vector table offsets from vector base (`VBAR` or `0xFFFF0000`).
pub mod vector_offset {
    /// Reset vector offset.
    pub const RESET: u32 = 0x00;
    /// Undefined instruction vector offset.
    pub const UNDEFINED_INSTRUCTION: u32 = 0x04;
    /// Software Interrupt (SVC) vector offset.
    pub const SOFTWARE_INTERRUPT: u32 = 0x08;
    /// Prefetch Abort vector offset.
    pub const PREFETCH_ABORT: u32 = 0x0C;
    /// Data Abort vector offset.
    pub const DATA_ABORT: u32 = 0x10;
    /// Reserved vector offset.
    pub const RESERVED: u32 = 0x14;
    /// IRQ vector offset.
    pub const IRQ: u32 = 0x18;
    /// FIQ vector offset.
    pub const FIQ: u32 = 0x1C;
}

/// ARM 32-bit general register state at exception entry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Arm32Registers {
    /// R0 through R12 general registers.
    pub r: [u32; 13],
    /// Stack Pointer (R13).
    pub sp: u32,
    /// Link Register (R14).
    pub lr: u32,
    /// Program Counter (R15).
    pub pc: u32,
    /// Current Program Status Register.
    pub cpsr: u32,
    /// Data Fault Status Register.
    pub dfsr: u32,
    /// Data Fault Address Register.
    pub dfar: u32,
    /// Instruction Fault Status Register.
    pub ifsr: u32,
    /// Instruction Fault Address Register.
    pub ifar: u32,
}

impl Arm32Registers {
    /// Checks whether the processor was in Thumb mode at exception time.
    #[must_use]
    pub const fn is_thumb(&self) -> bool {
        (self.cpsr & CPSR_THUMB_STATE) != 0
    }

    /// Checks whether IRQs were masked at exception time.
    #[must_use]
    pub const fn are_irqs_disabled(&self) -> bool {
        (self.cpsr & CPSR_IRQ_DISABLED) != 0
    }
}
