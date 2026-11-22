//! # ARMv7-A CP15 System Control Coprocessor
//!
//! Provides architectural register definitions, bitfield flags, and accessors
//! for the ARM CP15 system control coprocessor in 32-bit ARM firmware environments.

/// System Control Register (`SCTLR`) bitflags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Sctlr(pub u32);

impl Sctlr {
    /// MMU enable (`M`, bit 0).
    pub const MMU_ENABLE: Self = Self(1 << 0);
    /// Strict alignment fault checking enable (`A`, bit 1).
    pub const ALIGNMENT_CHECK: Self = Self(1 << 1);
    /// Level 1 data cache enable (`C`, bit 2).
    pub const DATA_CACHE_ENABLE: Self = Self(1 << 2);
    /// Branch prediction enable (`Z`, bit 11).
    pub const BRANCH_PREDICTION: Self = Self(1 << 11);
    /// Instruction cache enable (`I`, bit 12).
    pub const INSTRUCTION_CACHE_ENABLE: Self = Self(1 << 12);
    /// High exception vectors select (`V`, bit 13): 0 = normal (0x00000000), 1 = high (0xFFFF0000).
    pub const HIGH_EXCEPTION_VECTORS: Self = Self(1 << 13);
    /// Round-robin cache replacement strategy (`RR`, bit 14).
    pub const ROUND_ROBIN_CACHE: Self = Self(1 << 14);
    /// Hardware access flag enable (`AFE`, bit 29).
    pub const ACCESS_FLAG_ENABLE: Self = Self(1 << 29);
    /// `TEX` remap enable (`TRE`, bit 28).
    pub const TEX_REMAP_ENABLE: Self = Self(1 << 28);
    /// Thumb Exception enable (`TE`, bit 30): exceptions taken in Thumb state.
    pub const THUMB_EXCEPTION_ENABLE: Self = Self(1 << 30);
    /// Exception Endianness (`EE`, bit 25): 0 = Little-endian, 1 = Big-endian.
    pub const EXCEPTION_BIG_ENDIAN: Self = Self(1 << 25);

    /// Checks if a given flag is set.
    #[must_use]
    pub const fn contains(self, flag: Self) -> bool {
        (self.0 & flag.0) == flag.0
    }

    /// Returns `true` if the MMU is enabled.
    #[must_use]
    pub const fn is_mmu_enabled(self) -> bool {
        self.contains(Self::MMU_ENABLE)
    }

    /// Returns `true` if the data cache is enabled.
    #[must_use]
    pub const fn is_data_cache_enabled(self) -> bool {
        self.contains(Self::DATA_CACHE_ENABLE)
    }

    /// Returns `true` if the instruction cache is enabled.
    #[must_use]
    pub const fn is_instruction_cache_enabled(self) -> bool {
        self.contains(Self::INSTRUCTION_CACHE_ENABLE)
    }

    /// Returns `true` if high exception vectors (0xFFFF0000) are selected.
    #[must_use]
    pub const fn is_high_vectors(self) -> bool {
        self.contains(Self::HIGH_EXCEPTION_VECTORS)
    }
}

/// Translation Table Base Control Register (`TTBCR`) bitflags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Ttbcr(pub u32);

impl Ttbcr {
    /// Extended Address Enable (`EAE`, bit 31): selects LPAE 64-bit descriptors.
    pub const EAE: Self = Self(1 << 31);
    /// Translation table boundary size mask (`N`, bits 2:0) for TTBR0.
    pub const N_MASK: u32 = 0x07;

    /// Returns `true` if Long-descriptor (LPAE) translation table format is enabled.
    #[must_use]
    pub const fn is_lpae_enabled(self) -> bool {
        (self.0 & Self::EAE.0) != 0
    }

    /// Returns the table boundary division field `N`.
    #[must_use]
    pub const fn boundary_size(self) -> u32 {
        self.0 & Self::N_MASK
    }
}

/// Domain Access Control Register (`DACR`) access values for 16 domains.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Dacr(pub u32);

impl Dacr {
    /// Domain access: No access (generates domain fault).
    pub const NO_ACCESS: u32 = 0b00;
    /// Domain access: Client (accesses checked against permission bits in TLB entry).
    pub const CLIENT: u32 = 0b01;
    /// Domain access: Manager (accesses not checked against permission bits).
    pub const MANAGER: u32 = 0b11;

    /// Sets the access permission for a specific domain (0..15).
    #[must_use]
    #[allow(clippy::cast_lossless)]
    pub const fn with_domain(self, domain: u8, permission: u32) -> Self {
        let shift = (domain as u32 & 0x0F) * 2;
        let mask = !(0b11 << shift);
        Self((self.0 & mask) | ((permission & 0b11) << shift))
    }

    /// Gets the access permission for a specific domain (0..15).
    #[must_use]
    #[allow(clippy::cast_lossless)]
    pub const fn domain_permission(self, domain: u8) -> u32 {
        let shift = (domain as u32 & 0x0F) * 2;
        (self.0 >> shift) & 0b11
    }
}

/// Coprocessor Access Control Register (`CPACR`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Cpacr(pub u32);

impl Cpacr {
    /// Access denied to coprocessor.
    pub const ACCESS_DENIED: u32 = 0b00;
    /// Privileged access only.
    pub const ACCESS_PRIVILEGED: u32 = 0b01;
    /// Full access (user and privileged).
    pub const ACCESS_FULL: u32 = 0b11;

    /// Configures access for a coprocessor index (0..13).
    #[must_use]
    #[allow(clippy::cast_lossless)]
    pub const fn with_cp_access(self, cp_index: u8, access: u32) -> Self {
        let shift = (cp_index as u32 & 0x0F) * 2;
        let mask = !(0b11 << shift);
        Self((self.0 & mask) | ((access & 0b11) << shift))
    }

    /// Enables full access to VFP/NEON coprocessors CP10 and CP11.
    #[must_use]
    pub const fn with_vfp_enabled(self) -> Self {
        self.with_cp_access(10, Self::ACCESS_FULL)
            .with_cp_access(11, Self::ACCESS_FULL)
    }
}

/// Reads the System Control Register (`SCTLR`).
#[must_use]
pub fn read_sctlr() -> Sctlr {
    #[cfg(all(target_arch = "arm", any(target_os = "none", target_os = "uefi")))]
    unsafe {
        let val: u32;
        core::arch::asm!("mrc p15, 0, {0}, c1, c0, 0", out(reg) val, options(nostack, preserves_flags));
        Sctlr(val)
    }
    #[cfg(not(all(target_arch = "arm", any(target_os = "none", target_os = "uefi"))))]
    Sctlr(0)
}

/// Writes the System Control Register (`SCTLR`).
///
/// # Safety
/// Modifying system control registers impacts memory translation, cache behavior, and exception dispatch.
pub unsafe fn write_sctlr(sctlr: Sctlr) {
    #[cfg(all(target_arch = "arm", any(target_os = "none", target_os = "uefi")))]
    unsafe {
        core::arch::asm!("mcr p15, 0, {0}, c1, c0, 0", in(reg) sctlr.0, options(nostack, preserves_flags));
    }
    #[cfg(not(all(target_arch = "arm", any(target_os = "none", target_os = "uefi"))))]
    let _ = sctlr;
}

/// Reads the Translation Table Base Register 0 (`TTBR0`).
#[must_use]
pub fn read_ttbr0() -> u32 {
    #[cfg(all(target_arch = "arm", any(target_os = "none", target_os = "uefi")))]
    unsafe {
        let val: u32;
        core::arch::asm!("mrc p15, 0, {0}, c2, c0, 0", out(reg) val, options(nostack, preserves_flags));
        val
    }
    #[cfg(not(all(target_arch = "arm", any(target_os = "none", target_os = "uefi"))))]
    0
}

/// Writes the Translation Table Base Register 0 (`TTBR0`).
///
/// # Safety
/// Modifying TTBR0 changes the active first-level translation table.
pub unsafe fn write_ttbr0(val: u32) {
    #[cfg(all(target_arch = "arm", any(target_os = "none", target_os = "uefi")))]
    unsafe {
        core::arch::asm!("mcr p15, 0, {0}, c2, c0, 0", in(reg) val, options(nostack, preserves_flags));
    }
    #[cfg(not(all(target_arch = "arm", any(target_os = "none", target_os = "uefi"))))]
    let _ = val;
}

/// Reads the Vector Base Address Register (`VBAR`).
#[must_use]
pub fn read_vbar() -> u32 {
    #[cfg(all(target_arch = "arm", any(target_os = "none", target_os = "uefi")))]
    unsafe {
        let val: u32;
        core::arch::asm!("mrc p15, 0, {0}, c12, c0, 0", out(reg) val, options(nostack, preserves_flags));
        val
    }
    #[cfg(not(all(target_arch = "arm", any(target_os = "none", target_os = "uefi"))))]
    0
}

/// Writes the Vector Base Address Register (`VBAR`).
///
/// # Safety
/// Modifying VBAR redirects all hardware exception vectors.
pub unsafe fn write_vbar(val: u32) {
    #[cfg(all(target_arch = "arm", any(target_os = "none", target_os = "uefi")))]
    unsafe {
        core::arch::asm!("mcr p15, 0, {0}, c12, c0, 0", in(reg) val, options(nostack, preserves_flags));
    }
    #[cfg(not(all(target_arch = "arm", any(target_os = "none", target_os = "uefi"))))]
    let _ = val;
}
