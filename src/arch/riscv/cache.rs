//! # RISC-V Cache Management Operations (CMO)
//!
//! Implements RISC-V `Zicbom` extension operations (`cbo.clean`, `cbo.flush`, `cbo.inval`)
//! and instruction cache fence (`fence.i`) for 64-bit RISC-V systems.

use crate::arch::common::cache::cache_line_span;

/// The standard cache block size for RISC-V CMO operations (typically 64 bytes).
pub const RISCV_CACHE_BLOCK_SIZE: usize = 64;

/// Executes a `FENCE.I` instruction to synchronize instruction and data streams.
#[inline]
pub fn fence_i() {
    #[cfg(all(target_arch = "riscv64", any(target_os = "none", target_os = "uefi")))]
    unsafe {
        core::arch::asm!("fence.i", options(nostack, preserves_flags));
    }
}

/// Cleans a cache block containing the specified address to the point of coherency (`cbo.clean`).
#[inline]
pub fn cbo_clean(address: usize) {
    #[cfg(all(target_arch = "riscv64", any(target_os = "none", target_os = "uefi")))]
    unsafe {
        core::arch::asm!("cbo.clean ({0})", in(reg) address, options(nostack, preserves_flags));
    }
    #[cfg(not(all(target_arch = "riscv64", any(target_os = "none", target_os = "uefi"))))]
    let _ = address;
}

/// Flushes (cleans and invalidates) a cache block (`cbo.flush`).
#[inline]
pub fn cbo_flush(address: usize) {
    #[cfg(all(target_arch = "riscv64", any(target_os = "none", target_os = "uefi")))]
    unsafe {
        core::arch::asm!("cbo.flush ({0})", in(reg) address, options(nostack, preserves_flags));
    }
    #[cfg(not(all(target_arch = "riscv64", any(target_os = "none", target_os = "uefi"))))]
    let _ = address;
}

/// Invalidates a cache block (`cbo.inval`).
///
/// # Safety
/// Discards modified cache data in the block without writing back to main memory.
#[inline]
pub unsafe fn cbo_inval(address: usize) {
    #[cfg(all(target_arch = "riscv64", any(target_os = "none", target_os = "uefi")))]
    unsafe {
        core::arch::asm!("cbo.inval ({0})", in(reg) address, options(nostack, preserves_flags));
    }
    #[cfg(not(all(target_arch = "riscv64", any(target_os = "none", target_os = "uefi"))))]
    let _ = address;
}

/// Writes back (cleans) a range of cache lines to memory.
pub fn writeback_data_cache_range(address: usize, length: usize) {
    let (start, span_len) = cache_line_span(address, length, RISCV_CACHE_BLOCK_SIZE);
    let mut offset = 0;
    while offset < span_len {
        cbo_clean(start + offset);
        offset += RISCV_CACHE_BLOCK_SIZE;
    }
}

/// Writes back and invalidates a range of cache lines.
pub fn writeback_invalidate_data_cache_range(address: usize, length: usize) {
    let (start, span_len) = cache_line_span(address, length, RISCV_CACHE_BLOCK_SIZE);
    let mut offset = 0;
    while offset < span_len {
        cbo_flush(start + offset);
        offset += RISCV_CACHE_BLOCK_SIZE;
    }
}
