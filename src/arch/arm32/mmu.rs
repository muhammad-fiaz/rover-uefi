//! # ARMv7-A MMU and Translation Tables
//!
//! Page table descriptors, memory attribute bits, and TLB management
//! for ARMv7-A Short-descriptor and Long-descriptor (LPAE) translation.

/// First-level translation descriptor types in ARMv7-A short-descriptor format.
pub mod first_level_type {
    /// Fault translation descriptor.
    pub const FAULT: u32 = 0b00;
    /// Pointer to second-level page table descriptor.
    pub const PAGE_TABLE: u32 = 0b01;
    /// 1 MiB Section or 16 MiB Supersection descriptor.
    pub const SECTION: u32 = 0b10;
    /// Reserved descriptor.
    pub const RESERVED: u32 = 0b11;
}

/// Standard 1 MiB Section descriptor helper.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct SectionDescriptor(pub u32);

impl SectionDescriptor {
    /// Type mask (bits 1:0).
    pub const TYPE_MASK: u32 = 0b11;
    /// Bufferable bit (`B`, bit 2).
    pub const BUFFERABLE: u32 = 1 << 2;
    /// Cacheable bit (`C`, bit 3).
    pub const CACHEABLE: u32 = 1 << 3;
    /// Execute-never bit (`XN`, bit 4).
    pub const EXECUTE_NEVER: u32 = 1 << 4;
    /// Domain shift (bits 8:5).
    pub const DOMAIN_SHIFT: u32 = 5;
    /// Access permission bit 2 (`AP[2]`, bit 15): Read-Only when 1, Read/Write when 0.
    pub const AP_READ_ONLY: u32 = 1 << 15;
    /// Shareable bit (`S`, bit 16).
    pub const SHAREABLE: u32 = 1 << 16;
    /// Non-global bit (`nG`, bit 17).
    pub const NON_GLOBAL: u32 = 1 << 17;
    /// Supersection select bit (bit 18).
    pub const SUPERSECTION: u32 = 1 << 18;
    /// Non-secure bit (`NS`, bit 19).
    pub const NON_SECURE: u32 = 1 << 19;

    /// Creates a 1 MiB Section descriptor mapped to a physical base address.
    #[must_use]
    #[allow(clippy::cast_lossless)]
    pub const fn new(physical_address: u32, domain: u8, flags: u32) -> Self {
        let base = physical_address & 0xFFF0_0000;
        let dom = ((domain as u32) & 0x0F) << Self::DOMAIN_SHIFT;
        Self(base | dom | first_level_type::SECTION | flags)
    }

    /// Returns the mapped 1 MiB physical section base address.
    #[must_use]
    pub const fn physical_address(self) -> u32 {
        self.0 & 0xFFF0_0000
    }

    /// Returns whether the section is execute-never.
    #[must_use]
    pub const fn is_execute_never(self) -> bool {
        (self.0 & Self::EXECUTE_NEVER) != 0
    }

    /// Returns whether the section is read-only.
    #[must_use]
    pub const fn is_read_only(self) -> bool {
        (self.0 & Self::AP_READ_ONLY) != 0
    }

    /// Returns whether the section is marked shareable.
    #[must_use]
    pub const fn is_shareable(self) -> bool {
        (self.0 & Self::SHAREABLE) != 0
    }
}

/// Second-level 4 KiB Small Page descriptor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct SmallPageDescriptor(pub u32);

impl SmallPageDescriptor {
    /// Small page type identifier (bit 1 is 1).
    pub const TYPE_SMALL_PAGE: u32 = 0b10;
    /// Bufferable bit (`B`, bit 2).
    pub const BUFFERABLE: u32 = 1 << 2;
    /// Cacheable bit (`C`, bit 3).
    pub const CACHEABLE: u32 = 1 << 3;
    /// Access permission read-only bit (`AP[2]`, bit 9).
    pub const AP_READ_ONLY: u32 = 1 << 9;
    /// Shareable bit (`S`, bit 10).
    pub const SHAREABLE: u32 = 1 << 10;
    /// Non-global bit (`nG`, bit 11).
    pub const NON_GLOBAL: u32 = 1 << 11;
    /// Execute-never bit (`XN`, bit 0).
    pub const EXECUTE_NEVER: u32 = 1 << 0;

    /// Creates a 4 KiB Small Page descriptor.
    #[must_use]
    pub const fn new(physical_address: u32, flags: u32) -> Self {
        let base = physical_address & 0xFFFF_F000;
        Self(base | Self::TYPE_SMALL_PAGE | flags)
    }

    /// Returns the physical 4 KiB page base address.
    #[must_use]
    pub const fn physical_address(self) -> u32 {
        self.0 & 0xFFFF_F000
    }
}

/// Invalidates the entire Unified TLB.
pub fn tlb_invalidate_all() {
    #[cfg(all(target_arch = "arm", any(target_os = "none", target_os = "uefi")))]
    unsafe {
        core::arch::asm!("mcr p15, 0, {0}, c8, c7, 0", in(reg) 0u32, options(nostack, preserves_flags));
    }
}

/// Invalidates a TLB entry matching a Modified Virtual Address (`MVA`).
pub fn tlb_invalidate_mva(mva: u32) {
    let aligned = mva & 0xFFFF_F000;
    #[cfg(all(target_arch = "arm", any(target_os = "none", target_os = "uefi")))]
    unsafe {
        core::arch::asm!("mcr p15, 0, {0}, c8, c7, 1", in(reg) aligned, options(nostack, preserves_flags));
    }
    #[cfg(not(all(target_arch = "arm", any(target_os = "none", target_os = "uefi"))))]
    let _ = aligned;
}
