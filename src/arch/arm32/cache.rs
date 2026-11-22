//! # ARM 32-bit Cache and Barrier Operations
//!
//! Provides ARMv7-A cache maintenance operations and pipeline/memory barriers (DMB, DSB, ISB).

use crate::arch::common::cache::cache_line_span;

/// The standard cache line size on ARM32 (ARMv7-A) cores (32 or 64 bytes, 64-byte default for safe line spans).
pub const ARM32_CACHE_LINE_SIZE: usize = 64;

/// Data Memory Barrier (`DMB`).
/// Ensures that all explicit memory accesses appear to have completed before subsequent accesses.
pub fn dmb() {
    #[cfg(all(target_arch = "arm", any(target_os = "none", target_os = "uefi")))]
    unsafe {
        core::arch::asm!("dmb sy", options(nostack, preserves_flags));
    }
}

/// Data Synchronization Barrier (`DSB`).
/// Blocks execution until all memory accesses have completed.
pub fn dsb() {
    #[cfg(all(target_arch = "arm", any(target_os = "none", target_os = "uefi")))]
    unsafe {
        core::arch::asm!("dsb sy", options(nostack, preserves_flags));
    }
}

/// Instruction Synchronization Barrier (`ISB`).
/// Flushes the CPU pipeline and fetches subsequent instructions anew.
pub fn isb() {
    #[cfg(all(target_arch = "arm", any(target_os = "none", target_os = "uefi")))]
    unsafe {
        core::arch::asm!("isb sy", options(nostack, preserves_flags));
    }
}

/// Invalidates the entire instruction cache.
pub fn invalidate_instruction_cache() {
    #[cfg(all(target_arch = "arm", any(target_os = "none", target_os = "uefi")))]
    unsafe {
        core::arch::asm!(
            "mcr p15, 0, {0}, c7, c5, 0",
            "dsb sy",
            "isb sy",
            in(reg) 0u32,
            options(nostack, preserves_flags)
        );
    }
}

/// Writes back (cleans) a range of data cache lines by Modified Virtual Address (`MVA`) to `PoC`.
#[allow(clippy::cast_possible_truncation)]
pub fn writeback_data_cache_range(address: usize, length: usize) {
    let (start, span_len) = cache_line_span(address, length, ARM32_CACHE_LINE_SIZE);
    let mut offset = 0;
    while offset < span_len {
        let va = (start + offset) as u32;
        #[cfg(all(target_arch = "arm", any(target_os = "none", target_os = "uefi")))]
        unsafe {
            core::arch::asm!("mcr p15, 0, {0}, c7, c10, 1", in(reg) va, options(nostack, preserves_flags));
        }
        #[cfg(not(all(target_arch = "arm", any(target_os = "none", target_os = "uefi"))))]
        let _ = va;
        offset += ARM32_CACHE_LINE_SIZE;
    }
    dsb();
}

/// Invalidates a range of data cache lines by `MVA` to `PoC`.
///
/// # Safety
/// Discards modified cache lines without writing back to memory.
#[allow(clippy::cast_possible_truncation)]
pub unsafe fn invalidate_data_cache_range(address: usize, length: usize) {
    let (start, span_len) = cache_line_span(address, length, ARM32_CACHE_LINE_SIZE);
    let mut offset = 0;
    while offset < span_len {
        let va = (start + offset) as u32;
        #[cfg(all(target_arch = "arm", any(target_os = "none", target_os = "uefi")))]
        unsafe {
            core::arch::asm!("mcr p15, 0, {0}, c7, c6, 1", in(reg) va, options(nostack, preserves_flags));
        }
        #[cfg(not(all(target_arch = "arm", any(target_os = "none", target_os = "uefi"))))]
        let _ = va;
        offset += ARM32_CACHE_LINE_SIZE;
    }
    dsb();
}

/// Writes back and invalidates a range of data cache lines by `MVA` to `PoC`.
#[allow(clippy::cast_possible_truncation)]
pub fn writeback_invalidate_data_cache_range(address: usize, length: usize) {
    let (start, span_len) = cache_line_span(address, length, ARM32_CACHE_LINE_SIZE);
    let mut offset = 0;
    while offset < span_len {
        let va = (start + offset) as u32;
        #[cfg(all(target_arch = "arm", any(target_os = "none", target_os = "uefi")))]
        unsafe {
            core::arch::asm!("mcr p15, 0, {0}, c7, c14, 1", in(reg) va, options(nostack, preserves_flags));
        }
        #[cfg(not(all(target_arch = "arm", any(target_os = "none", target_os = "uefi"))))]
        let _ = va;
        offset += ARM32_CACHE_LINE_SIZE;
    }
    dsb();
}
