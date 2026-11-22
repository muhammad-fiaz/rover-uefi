//! # `LoongArch` Paging and TLB Management
//!
//! Page table entry layout, attribute bits, page directory levels,
//! and TLB invalidation (`invtlb`) primitives for `LoongArch64`.

/// Standard 4 KiB page size.
pub const LOONGARCH64_PAGE_SIZE_4K: usize = 4096;
/// Huge 2 MiB page size.
pub const LOONGARCH64_PAGE_SIZE_2M: usize = 2 * 1024 * 1024;
/// Huge 1 GiB page size.
pub const LOONGARCH64_PAGE_SIZE_1G: usize = 1024 * 1024 * 1024;

/// `LoongArch64` Page Table Entry (`PTE`) bitflags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct LoongArchPte(pub u64);

impl LoongArchPte {
    /// Valid bit (`V`, bit 0).
    pub const VALID: u64 = 1 << 0;
    /// Dirty bit (`D`, bit 1): writes are permitted when set.
    pub const DIRTY: u64 = 1 << 1;
    /// Privilege level mask (`PLV`, bits 3:2).
    pub const PLV_MASK: u64 = 0b11 << 2;
    /// Privilege level 0 (firmware/kernel).
    pub const PLV0: u64 = 0 << 2;
    /// Privilege level 3 (user).
    pub const PLV3: u64 = 3 << 2;
    /// Memory Access Type: Strongly-ordered Uncached (`SU`, bits 5:4 = 0b00).
    pub const MAT_UNCACHED: u64 = 0b00 << 4;
    /// Memory Access Type: Coherent Cached (`CC`, bits 5:4 = 0b01).
    pub const MAT_CACHED: u64 = 0b01 << 4;
    /// Global bit (`G`, bit 6).
    pub const GLOBAL: u64 = 1 << 6;
    /// Huge Page bit (`H`, bit 7).
    pub const HUGE_PAGE: u64 = 1 << 7;
    /// Writable bit (`W`, bit 8).
    pub const WRITABLE: u64 = 1 << 8;
    /// No-Execute bit (`NX`, bit 62).
    pub const NO_EXECUTE: u64 = 1 << 62;

    /// Creates a 4 KiB Page Table Entry.
    #[must_use]
    pub const fn new(physical_address: u64, flags: u64) -> Self {
        Self((physical_address & 0x000F_FFFF_FFFF_F000) | (flags & 0xC000_0000_0000_0FFF))
    }

    /// Returns the physical address from the PTE.
    #[must_use]
    pub const fn physical_address(self) -> u64 {
        self.0 & 0x000F_FFFF_FFFF_F000
    }

    /// Returns `true` if the entry is valid.
    #[must_use]
    pub const fn is_valid(self) -> bool {
        (self.0 & Self::VALID) != 0
    }

    /// Returns `true` if the entry is writable.
    #[must_use]
    pub const fn is_writable(self) -> bool {
        (self.0 & Self::WRITABLE) != 0
    }

    /// Returns `true` if the entry is execute-disabled.
    #[must_use]
    pub const fn is_no_execute(self) -> bool {
        (self.0 & Self::NO_EXECUTE) != 0
    }
}

/// Invalidate all TLB entries across all ASIDs (`invtlb 0x00`).
pub fn invtlb_all() {
    #[cfg(all(
        target_arch = "loongarch64",
        any(target_os = "none", target_os = "uefi")
    ))]
    unsafe {
        core::arch::asm!("invtlb 0x00, $r0, $r0", options(nostack, preserves_flags));
    }
}

/// Invalidate TLB entries matching a virtual address and current ASID (`invtlb 0x05`).
pub fn invtlb_vaddr(vaddr: usize) {
    #[cfg(all(
        target_arch = "loongarch64",
        any(target_os = "none", target_os = "uefi")
    ))]
    unsafe {
        core::arch::asm!("invtlb 0x05, $r0, {0}", in(reg) vaddr, options(nostack, preserves_flags));
    }
    #[cfg(not(all(
        target_arch = "loongarch64",
        any(target_os = "none", target_os = "uefi")
    )))]
    let _ = vaddr;
}
