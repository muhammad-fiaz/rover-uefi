//! # RISC-V Core Local Interruptor (CLINT)
//!
//! Provides memory-mapped register offsets and driver abstractions for the
//! RISC-V Core Local Interruptor (CLINT) managing machine-level software and timer interrupts.

use crate::arch::common::mmio::{read_u64, write_u32, write_u64};

/// Base offset of the Machine Software Interrupt Pending (MSIP) registers.
pub const CLINT_MSIP_BASE: usize = 0x0000;
/// Base offset of the Machine Timer Compare (MTIMECMP) registers.
pub const CLINT_MTIMECMP_BASE: usize = 0x4000;
/// Offset of the Machine Timer Counter (MTIME) 64-bit register.
pub const CLINT_MTIME_OFFSET: usize = 0xBFF8;

/// Core Local Interruptor (CLINT) MMIO wrapper.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clint {
    base_address: usize,
}

impl Clint {
    /// Creates a new CLINT instance at the given physical base address.
    #[must_use]
    pub const fn new(base_address: usize) -> Self {
        Self { base_address }
    }

    /// Triggers or clears a machine software interrupt on the specified hart.
    ///
    /// # Safety
    /// Base address must point to a mapped CLINT register block.
    pub unsafe fn set_msip(&self, hart_id: usize, trigger: bool) {
        let offset = CLINT_MSIP_BASE + (hart_id * 4);
        let val = u32::from(trigger);
        unsafe {
            write_u32(self.base_address + offset, val);
        }
    }

    /// Reads the current 64-bit machine timer counter (`mtime`).
    ///
    /// # Safety
    /// Base address must point to a mapped CLINT register block.
    #[must_use]
    pub unsafe fn read_mtime(&self) -> u64 {
        unsafe { read_u64(self.base_address + CLINT_MTIME_OFFSET) }
    }

    /// Sets the 64-bit timer compare register (`mtimecmp`) for a specific hart.
    ///
    /// # Safety
    /// Base address must point to a mapped CLINT register block.
    pub unsafe fn write_mtimecmp(&self, hart_id: usize, value: u64) {
        let offset = CLINT_MTIMECMP_BASE + (hart_id * 8);
        unsafe {
            write_u64(self.base_address + offset, value);
        }
    }
}
