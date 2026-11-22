//! # `LoongArch` I/O Control and Status Registers (IOCSR)
//!
//! Provides address space constants and accessor functions for `LoongArch`
//! per-core and chipset I/O Control and Status Registers (`iocsr`).

/// IOCSR Feature capabilities register (64-bit).
pub const IOCSR_FEATURES: u32 = 0x0000;
/// IOCSR Vendor identification string (64-bit).
pub const IOCSR_VENDOR: u32 = 0x0010;
/// IOCSR CPU model name string (64-bit).
pub const IOCSR_CPUNAME: u32 = 0x0020;
/// IOCSR Node count and online status (64-bit).
pub const IOCSR_NODECNT: u32 = 0x0008;

/// IOCSR Extended I/O Interrupt Controller (`EXTIOI`) enable register base.
pub const IOCSR_EXTIOI_EN_BASE: u32 = 0x1600;
/// IOCSR Extended I/O Interrupt Controller (`EXTIOI`) interrupt status base.
pub const IOCSR_EXTIOI_ISR_BASE: u32 = 0x1800;
/// IOCSR Extended I/O Interrupt Controller (`EXTIOI`) interrupt route base.
pub const IOCSR_EXTIOI_ROUTE_BASE: u32 = 0x1C00;

/// Reads a 32-bit value from an IOCSR register.
#[must_use]
pub fn iocsr_read32(address: u32) -> u32 {
    #[cfg(all(
        target_arch = "loongarch64",
        any(target_os = "none", target_os = "uefi")
    ))]
    unsafe {
        let val: u32;
        core::arch::asm!("iocsrrd.w {0}, {1}", out(reg) val, in(reg) address, options(nostack, preserves_flags));
        val
    }
    #[cfg(not(all(
        target_arch = "loongarch64",
        any(target_os = "none", target_os = "uefi")
    )))]
    {
        let _ = address;
        0
    }
}

/// Reads a 64-bit value from an IOCSR register.
#[must_use]
pub fn iocsr_read64(address: u32) -> u64 {
    #[cfg(all(
        target_arch = "loongarch64",
        any(target_os = "none", target_os = "uefi")
    ))]
    unsafe {
        let val: u64;
        core::arch::asm!("iocsrrd.d {0}, {1}", out(reg) val, in(reg) address, options(nostack, preserves_flags));
        val
    }
    #[cfg(not(all(
        target_arch = "loongarch64",
        any(target_os = "none", target_os = "uefi")
    )))]
    {
        let _ = address;
        0
    }
}

/// Writes a 32-bit value to an IOCSR register.
///
/// # Safety
/// Modifying IOCSR registers reconfigures hardware interrupt routing and core features.
pub unsafe fn iocsr_write32(address: u32, val: u32) {
    #[cfg(all(
        target_arch = "loongarch64",
        any(target_os = "none", target_os = "uefi")
    ))]
    unsafe {
        core::arch::asm!("iocsrwr.w {0}, {1}", in(reg) val, in(reg) address, options(nostack, preserves_flags));
    }
    #[cfg(not(all(
        target_arch = "loongarch64",
        any(target_os = "none", target_os = "uefi")
    )))]
    {
        let _ = address;
        let _ = val;
    }
}

/// Writes a 64-bit value to an IOCSR register.
///
/// # Safety
/// Modifying IOCSR registers reconfigures hardware interrupt routing and core features.
pub unsafe fn iocsr_write64(address: u32, val: u64) {
    #[cfg(all(
        target_arch = "loongarch64",
        any(target_os = "none", target_os = "uefi")
    ))]
    unsafe {
        core::arch::asm!("iocsrwr.d {0}, {1}", in(reg) val, in(reg) address, options(nostack, preserves_flags));
    }
    #[cfg(not(all(
        target_arch = "loongarch64",
        any(target_os = "none", target_os = "uefi")
    )))]
    {
        let _ = address;
        let _ = val;
    }
}
