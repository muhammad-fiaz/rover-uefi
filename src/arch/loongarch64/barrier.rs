//! # `LoongArch` Memory and Instruction Barriers
//!
//! Provides architectural data barrier (`dbar`) and instruction barrier (`ibar`)
//! instructions and barrier hints for `LoongArch64`.

/// Complete data barrier ordering all preceding reads/writes before subsequent reads/writes.
pub const DBAR_ANY: u32 = 0;
/// Synchronization barrier across all cores in the shareability domain.
pub const DBAR_SYNC: u32 = 1;

/// Executes a Data Barrier (`dbar`) with an architectural hint.
#[inline]
pub fn dbar(hint: u32) {
    #[cfg(all(
        target_arch = "loongarch64",
        any(target_os = "none", target_os = "uefi")
    ))]
    unsafe {
        match hint {
            0 => core::arch::asm!("dbar 0", options(nostack, preserves_flags)),
            1 => core::arch::asm!("dbar 1", options(nostack, preserves_flags)),
            _ => core::arch::asm!("dbar 0", options(nostack, preserves_flags)),
        }
    }
    #[cfg(not(all(
        target_arch = "loongarch64",
        any(target_os = "none", target_os = "uefi")
    )))]
    let _ = hint;
}

/// Executes an Instruction Barrier (`ibar`) with an architectural hint.
#[inline]
pub fn ibar(hint: u32) {
    #[cfg(all(
        target_arch = "loongarch64",
        any(target_os = "none", target_os = "uefi")
    ))]
    unsafe {
        match hint {
            0 => core::arch::asm!("ibar 0", options(nostack, preserves_flags)),
            _ => core::arch::asm!("ibar 0", options(nostack, preserves_flags)),
        }
    }
    #[cfg(not(all(
        target_arch = "loongarch64",
        any(target_os = "none", target_os = "uefi")
    )))]
    let _ = hint;
}
