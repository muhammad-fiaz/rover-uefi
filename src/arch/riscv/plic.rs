//! # RISC-V Platform-Level Interrupt Controller (PLIC)
//!
//! Provides memory-mapped register offsets and driver abstractions for the
//! RISC-V Platform-Level Interrupt Controller (PLIC).

use crate::arch::common::mmio::{read_u32, write_u32};

/// Maximum supported PLIC interrupt sources (1..1023).
pub const PLIC_MAX_SOURCES: u32 = 1024;

/// Base offset of the interrupt source priority array.
pub const PLIC_PRIORITY_BASE: usize = 0x00_0000;
/// Base offset of the interrupt pending bitfields.
pub const PLIC_PENDING_BASE: usize = 0x00_1000;
/// Base offset of the interrupt enable bitfields per context.
pub const PLIC_ENABLE_BASE: usize = 0x00_2000;
/// Stride between contexts in the enable array.
pub const PLIC_ENABLE_STRIDE: usize = 0x80;
/// Base offset of the context control blocks (threshold & claim/complete).
pub const PLIC_CONTEXT_BASE: usize = 0x20_0000;
/// Stride between context control blocks.
pub const PLIC_CONTEXT_STRIDE: usize = 0x1000;

/// Offset of the Priority Threshold register within a context block.
pub const PLIC_THRESHOLD_OFFSET: usize = 0x00;
/// Offset of the Claim / Complete register within a context block.
pub const PLIC_CLAIM_OFFSET: usize = 0x04;

/// Platform-Level Interrupt Controller (PLIC) MMIO wrapper.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plic {
    base_address: usize,
}

impl Plic {
    /// Creates a new PLIC instance at the given physical base address.
    #[must_use]
    pub const fn new(base_address: usize) -> Self {
        Self { base_address }
    }

    /// Sets the priority for an interrupt source (1..1023).
    ///
    /// # Safety
    /// Base address must point to a mapped PLIC register block.
    pub unsafe fn set_priority(&self, source: u32, priority: u32) {
        if source > 0 && source < PLIC_MAX_SOURCES {
            let offset = PLIC_PRIORITY_BASE + (source as usize * 4);
            unsafe {
                write_u32(self.base_address + offset, priority);
            }
        }
    }

    /// Returns `true` if an interrupt source is currently pending.
    ///
    /// # Safety
    /// Base address must point to a mapped PLIC register block.
    #[must_use]
    pub unsafe fn is_pending(&self, source: u32) -> bool {
        if source > 0 && source < PLIC_MAX_SOURCES {
            let word_index = (source / 32) as usize;
            let bit_index = source % 32;
            let offset = PLIC_PENDING_BASE + (word_index * 4);
            let val = unsafe { read_u32(self.base_address + offset) };
            (val & (1 << bit_index)) != 0
        } else {
            false
        }
    }

    /// Enables or disables an interrupt source for a specific hardware context.
    ///
    /// # Safety
    /// Base address must point to a mapped PLIC register block.
    pub unsafe fn set_enable(&self, context: u32, source: u32, enable: bool) {
        if source > 0 && source < PLIC_MAX_SOURCES {
            let word_index = (source / 32) as usize;
            let bit_index = source % 32;
            let offset =
                PLIC_ENABLE_BASE + (context as usize * PLIC_ENABLE_STRIDE) + (word_index * 4);
            let current = unsafe { read_u32(self.base_address + offset) };
            let new_val = if enable {
                current | (1 << bit_index)
            } else {
                current & !(1 << bit_index)
            };
            unsafe {
                write_u32(self.base_address + offset, new_val);
            }
        }
    }

    /// Sets the priority threshold for a context. Only interrupts with priority strictly greater
    /// than this threshold will be signaled.
    ///
    /// # Safety
    /// Base address must point to a mapped PLIC register block.
    pub unsafe fn set_threshold(&self, context: u32, threshold: u32) {
        let offset =
            PLIC_CONTEXT_BASE + (context as usize * PLIC_CONTEXT_STRIDE) + PLIC_THRESHOLD_OFFSET;
        unsafe {
            write_u32(self.base_address + offset, threshold);
        }
    }

    /// Claims the highest-priority pending interrupt for a context.
    /// Returns the interrupt ID, or 0 if no interrupt is pending.
    ///
    /// # Safety
    /// Base address must point to a mapped PLIC register block.
    #[must_use]
    pub unsafe fn claim(&self, context: u32) -> u32 {
        let offset =
            PLIC_CONTEXT_BASE + (context as usize * PLIC_CONTEXT_STRIDE) + PLIC_CLAIM_OFFSET;
        unsafe { read_u32(self.base_address + offset) }
    }

    /// Signals completion of interrupt handling for a context.
    ///
    /// # Safety
    /// Base address must point to a mapped PLIC register block.
    pub unsafe fn complete(&self, context: u32, source: u32) {
        let offset =
            PLIC_CONTEXT_BASE + (context as usize * PLIC_CONTEXT_STRIDE) + PLIC_CLAIM_OFFSET;
        unsafe {
            write_u32(self.base_address + offset, source);
        }
    }
}
