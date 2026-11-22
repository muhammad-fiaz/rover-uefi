//! # IA-32 Control Registers
//!
//! Architectural definitions, bitflags, and read/write primitives
//! for 32-bit x86 control registers (CR0, CR2, CR3, CR4).

/// IA-32 Control Register 0 (`CR0`) bitflags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Cr0Flags(pub u32);

impl Cr0Flags {
    /// Protection Enable (`PE`, bit 0).
    pub const PROTECTION_ENABLE: Self = Self(1 << 0);
    /// Monitor Coprocessor (`MP`, bit 1).
    pub const MONITOR_COPROCESSOR: Self = Self(1 << 1);
    /// Emulation (`EM`, bit 2).
    pub const EMULATION: Self = Self(1 << 2);
    /// Task Switched (`TS`, bit 3).
    pub const TASK_SWITCHED: Self = Self(1 << 3);
    /// Extension Type (`ET`, bit 4).
    pub const EXTENSION_TYPE: Self = Self(1 << 4);
    /// Numeric Error (`NE`, bit 5).
    pub const NUMERIC_ERROR: Self = Self(1 << 5);
    /// Write Protect (`WP`, bit 16).
    pub const WRITE_PROTECT: Self = Self(1 << 16);
    /// Alignment Mask (`AM`, bit 18).
    pub const ALIGNMENT_MASK: Self = Self(1 << 18);
    /// Not Write-through (`NW`, bit 29).
    pub const NOT_WRITE_THROUGH: Self = Self(1 << 29);
    /// Cache Disable (`CD`, bit 30).
    pub const CACHE_DISABLE: Self = Self(1 << 30);
    /// Paging (`PG`, bit 31).
    pub const PAGING: Self = Self(1 << 31);

    /// Checks if a specific flag is set.
    #[must_use]
    pub const fn contains(self, flag: Self) -> bool {
        (self.0 & flag.0) == flag.0
    }

    /// Returns `true` if protected mode is enabled.
    #[must_use]
    pub const fn is_protected_mode(self) -> bool {
        self.contains(Self::PROTECTION_ENABLE)
    }

    /// Returns `true` if paging is enabled.
    #[must_use]
    pub const fn is_paging_enabled(self) -> bool {
        self.contains(Self::PAGING)
    }

    /// Returns `true` if write protection is enabled for ring 0.
    #[must_use]
    pub const fn is_write_protect(self) -> bool {
        self.contains(Self::WRITE_PROTECT)
    }
}

/// IA-32 Control Register 4 (`CR4`) bitflags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Cr4Flags(pub u32);

impl Cr4Flags {
    /// Virtual-8086 Mode Extensions (`VME`, bit 0).
    pub const VME: Self = Self(1 << 0);
    /// Protected-Mode Virtual Interrupts (`PVI`, bit 1).
    pub const PVI: Self = Self(1 << 1);
    /// Time Stamp Disable (`TSD`, bit 2).
    pub const TSD: Self = Self(1 << 2);
    /// Debugging Extensions (`DE`, bit 3).
    pub const DE: Self = Self(1 << 3);
    /// Page Size Extensions (`PSE`, bit 4) enables 4 MiB pages.
    pub const PSE: Self = Self(1 << 4);
    /// Physical Address Extension (`PAE`, bit 5) enables 36-bit addressing.
    pub const PAE: Self = Self(1 << 5);
    /// Machine-Check Enable (`MCE`, bit 6).
    pub const MCE: Self = Self(1 << 6);
    /// Page Global Enable (`PGE`, bit 7).
    pub const PGE: Self = Self(1 << 7);
    /// Performance-Monitoring Counter Enable (`PCE`, bit 8).
    pub const PCE: Self = Self(1 << 8);
    /// Operating System Support for FXSAVE and FXRSTOR (`OSFXSR`, bit 9).
    pub const OSFXSR: Self = Self(1 << 9);
    /// Operating System Support for Unmasked SIMD Floating-Point Exceptions (`OSXMMEXCPT`, bit 10).
    pub const OSXMMEXCPT: Self = Self(1 << 10);
    /// Supervisor Mode Execution Prevention (`SMEP`, bit 20).
    pub const SMEP: Self = Self(1 << 20);
    /// Supervisor Mode Access Prevention (`SMAP`, bit 21).
    pub const SMAP: Self = Self(1 << 21);

    /// Checks if a specific flag is set.
    #[must_use]
    pub const fn contains(self, flag: Self) -> bool {
        (self.0 & flag.0) == flag.0
    }

    /// Returns `true` if PAE is enabled.
    #[must_use]
    pub const fn is_pae_enabled(self) -> bool {
        self.contains(Self::PAE)
    }

    /// Returns `true` if PSE (4 MiB pages) is enabled.
    #[must_use]
    pub const fn is_pse_enabled(self) -> bool {
        self.contains(Self::PSE)
    }
}

/// Reads IA-32 `CR0`.
#[must_use]
pub fn read_cr0() -> Cr0Flags {
    #[cfg(all(target_arch = "x86", any(target_os = "none", target_os = "uefi")))]
    unsafe {
        let val: u32;
        core::arch::asm!("mov {0:e}, cr0", out(reg) val, options(nomem, nostack, preserves_flags));
        Cr0Flags(val)
    }
    #[cfg(not(all(target_arch = "x86", any(target_os = "none", target_os = "uefi"))))]
    Cr0Flags(0)
}

/// Writes IA-32 `CR0`.
///
/// # Safety
/// Modifying CR0 alters CPU operating modes (protection, paging, cache).
pub unsafe fn write_cr0(flags: Cr0Flags) {
    #[cfg(all(target_arch = "x86", any(target_os = "none", target_os = "uefi")))]
    unsafe {
        core::arch::asm!("mov cr0, {0:e}", in(reg) flags.0, options(nostack, preserves_flags));
    }
    #[cfg(not(all(target_arch = "x86", any(target_os = "none", target_os = "uefi"))))]
    let _ = flags;
}

/// Reads IA-32 `CR2` (Page Fault Linear Address).
#[must_use]
pub fn read_cr2() -> u32 {
    #[cfg(all(target_arch = "x86", any(target_os = "none", target_os = "uefi")))]
    unsafe {
        let val: u32;
        core::arch::asm!("mov {0:e}, cr2", out(reg) val, options(nomem, nostack, preserves_flags));
        val
    }
    #[cfg(not(all(target_arch = "x86", any(target_os = "none", target_os = "uefi"))))]
    0
}

/// Reads IA-32 `CR3` (Page Directory Base Register).
#[must_use]
pub fn read_cr3() -> u32 {
    #[cfg(all(target_arch = "x86", any(target_os = "none", target_os = "uefi")))]
    unsafe {
        let val: u32;
        core::arch::asm!("mov {0:e}, cr3", out(reg) val, options(nomem, nostack, preserves_flags));
        val
    }
    #[cfg(not(all(target_arch = "x86", any(target_os = "none", target_os = "uefi"))))]
    0
}

/// Writes IA-32 `CR3`.
///
/// # Safety
/// Reloading CR3 invalidates non-global TLB entries and switches address spaces.
pub unsafe fn write_cr3(val: u32) {
    #[cfg(all(target_arch = "x86", any(target_os = "none", target_os = "uefi")))]
    unsafe {
        core::arch::asm!("mov cr3, {0:e}", in(reg) val, options(nostack, preserves_flags));
    }
    #[cfg(not(all(target_arch = "x86", any(target_os = "none", target_os = "uefi"))))]
    let _ = val;
}

/// Reads IA-32 `CR4`.
#[must_use]
pub fn read_cr4() -> Cr4Flags {
    #[cfg(all(target_arch = "x86", any(target_os = "none", target_os = "uefi")))]
    unsafe {
        let val: u32;
        core::arch::asm!("mov {0:e}, cr4", out(reg) val, options(nomem, nostack, preserves_flags));
        Cr4Flags(val)
    }
    #[cfg(not(all(target_arch = "x86", any(target_os = "none", target_os = "uefi"))))]
    Cr4Flags(0)
}

/// Writes IA-32 `CR4`.
///
/// # Safety
/// Modifying CR4 alters architectural extensions (PAE, PGE, OSFXSR).
pub unsafe fn write_cr4(flags: Cr4Flags) {
    #[cfg(all(target_arch = "x86", any(target_os = "none", target_os = "uefi")))]
    unsafe {
        core::arch::asm!("mov cr4, {0:e}", in(reg) flags.0, options(nostack, preserves_flags));
    }
    #[cfg(not(all(target_arch = "x86", any(target_os = "none", target_os = "uefi"))))]
    let _ = flags;
}
