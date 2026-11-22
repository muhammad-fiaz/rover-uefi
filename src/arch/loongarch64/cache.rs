//! # `LoongArch` Cache Maintenance Operations
//!
//! Provides cache line invalidation and write-back via `LoongArch` `cacop` instructions.

use crate::arch::common::cache::cache_line_span;

/// Typical cache line size on `LoongArch64` processors (64 bytes).
pub const LOONGARCH64_CACHE_LINE_SIZE: usize = 64;

/// CACOP operation code: Hit Invalidate L1 Instruction Cache (`HitInval_I`).
pub const CACOP_HIT_INVAL_I: u32 = 0x00;
/// CACOP operation code: Hit Invalidate L1 Data Cache (`HitInval_D`).
pub const CACOP_HIT_INVAL_D: u32 = 0x01;
/// CACOP operation code: Hit Writeback and Invalidate L1 Data Cache (`HitWbInval_D`).
pub const CACOP_HIT_WB_INVAL_D: u32 = 0x15;

/// Executes a cache maintenance operation (`cacop`) at an address.
#[inline]
pub fn cacop(op: u32, address: usize) {
    #[cfg(all(
        target_arch = "loongarch64",
        any(target_os = "none", target_os = "uefi")
    ))]
    unsafe {
        match op {
            0x00 => {
                core::arch::asm!("cacop 0x00, {0}, 0", in(reg) address, options(nostack, preserves_flags))
            }
            0x01 => {
                core::arch::asm!("cacop 0x01, {0}, 0", in(reg) address, options(nostack, preserves_flags))
            }
            0x15 => {
                core::arch::asm!("cacop 0x15, {0}, 0", in(reg) address, options(nostack, preserves_flags))
            }
            _ => {
                core::arch::asm!("cacop 0x01, {0}, 0", in(reg) address, options(nostack, preserves_flags))
            }
        }
    }
    #[cfg(not(all(
        target_arch = "loongarch64",
        any(target_os = "none", target_os = "uefi")
    )))]
    {
        let _ = op;
        let _ = address;
    }
}

/// Invalidates a range of instruction cache lines.
pub fn invalidate_instruction_cache_range(address: usize, length: usize) {
    let (start, span_len) = cache_line_span(address, length, LOONGARCH64_CACHE_LINE_SIZE);
    let mut offset = 0;
    while offset < span_len {
        cacop(CACOP_HIT_INVAL_I, start + offset);
        offset += LOONGARCH64_CACHE_LINE_SIZE;
    }
    super::barrier::ibar(0);
}

/// Writes back and invalidates a range of data cache lines.
pub fn writeback_invalidate_data_cache_range(address: usize, length: usize) {
    let (start, span_len) = cache_line_span(address, length, LOONGARCH64_CACHE_LINE_SIZE);
    let mut offset = 0;
    while offset < span_len {
        cacop(CACOP_HIT_WB_INVAL_D, start + offset);
        offset += LOONGARCH64_CACHE_LINE_SIZE;
    }
    super::barrier::dbar(super::barrier::DBAR_SYNC);
}
