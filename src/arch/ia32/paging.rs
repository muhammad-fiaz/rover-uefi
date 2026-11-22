//! # IA-32 Paging Structures
//!
//! Provides two-level 32-bit paging and three-level PAE (Physical Address Extension)
//! page table entries, attributes, and virtual address indexing.

/// Standard 4 KiB page size.
pub const IA32_PAGE_SIZE_4K: usize = 4096;
/// IA-32 PSE 4 MiB huge page size.
pub const IA32_PAGE_SIZE_4M: usize = 4 * 1024 * 1024;
/// IA-32 PAE 2 MiB large page size.
pub const IA32_PAGE_SIZE_2M: usize = 2 * 1024 * 1024;

/// Standard IA-32 Page Table Entry (PTE) flags for 32-bit paging.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct Pte32(pub u32);

impl Pte32 {
    /// Entry is present in physical memory (`P`, bit 0).
    pub const PRESENT: u32 = 1 << 0;
    /// Read/Write access (`R/W`, bit 1): 1 = Writable, 0 = Read-only.
    pub const WRITABLE: u32 = 1 << 1;
    /// User/Supervisor access (`U/S`, bit 2): 1 = User accessible, 0 = Supervisor only.
    pub const USER: u32 = 1 << 2;
    /// Page-level Write-Through (`PWT`, bit 3).
    pub const WRITE_THROUGH: u32 = 1 << 3;
    /// Page-level Cache Disable (`PCD`, bit 4).
    pub const CACHE_DISABLE: u32 = 1 << 4;
    /// Accessed flag (`A`, bit 5).
    pub const ACCESSED: u32 = 1 << 5;
    /// Dirty flag (`D`, bit 6).
    pub const DIRTY: u32 = 1 << 6;
    /// Global page flag (`G`, bit 8): not flushed on CR3 reload if CR4.PGE is set.
    pub const GLOBAL: u32 = 1 << 8;

    /// Creates a 4 KiB PTE pointing to a physical address.
    #[must_use]
    pub const fn new(physical_address: u32, flags: u32) -> Self {
        Self((physical_address & 0xFFFF_F000) | (flags & 0xFFF))
    }

    /// Returns the mapped 4 KiB physical address.
    #[must_use]
    pub const fn physical_address(self) -> u32 {
        self.0 & 0xFFFF_F000
    }

    /// Returns `true` if the entry is marked present.
    #[must_use]
    pub const fn is_present(self) -> bool {
        (self.0 & Self::PRESENT) != 0
    }

    /// Returns `true` if the entry allows writing.
    #[must_use]
    pub const fn is_writable(self) -> bool {
        (self.0 & Self::WRITABLE) != 0
    }
}

/// Standard IA-32 Page Directory Entry (PDE) for 32-bit paging.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct Pde32(pub u32);

impl Pde32 {
    /// Present flag (bit 0).
    pub const PRESENT: u32 = 1 << 0;
    /// Read/Write flag (bit 1).
    pub const WRITABLE: u32 = 1 << 1;
    /// User/Supervisor flag (bit 2).
    pub const USER: u32 = 1 << 2;
    /// Page Size flag (`PS`, bit 7): 1 = 4 MiB huge page, 0 = Page Table pointer.
    pub const PAGE_SIZE_4M: u32 = 1 << 7;

    /// Creates a PDE pointing to a 4 KiB Page Table.
    #[must_use]
    pub const fn new_table(pt_physical_address: u32, flags: u32) -> Self {
        Self((pt_physical_address & 0xFFFF_F000) | (flags & 0xFFF))
    }

    /// Creates a PDE mapping a 4 MiB huge page.
    #[must_use]
    pub const fn new_4m_page(physical_address: u32, flags: u32) -> Self {
        Self((physical_address & 0xFFC0_0000) | Self::PAGE_SIZE_4M | (flags & 0x3F_FFFF))
    }

    /// Returns whether this PDE maps a 4 MiB huge page.
    #[must_use]
    pub const fn is_4m_page(self) -> bool {
        (self.0 & Self::PAGE_SIZE_4M) != 0
    }

    /// Returns `true` if the entry is present.
    #[must_use]
    pub const fn is_present(self) -> bool {
        (self.0 & Self::PRESENT) != 0
    }
}

/// Computes the Page Directory index (bits 31:22) for a 32-bit linear address.
#[must_use]
pub const fn pde_index_32(vaddr: u32) -> usize {
    ((vaddr >> 22) & 0x3FF) as usize
}

/// Computes the Page Table index (bits 21:12) for a 32-bit linear address.
#[must_use]
pub const fn pte_index_32(vaddr: u32) -> usize {
    ((vaddr >> 12) & 0x3FF) as usize
}

/// PAE (Physical Address Extension) 64-bit Page Table Entry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct PtePae(pub u64);

impl PtePae {
    /// Present flag (bit 0).
    pub const PRESENT: u64 = 1 << 0;
    /// Read/Write flag (bit 1).
    pub const WRITABLE: u64 = 1 << 1;
    /// User/Supervisor flag (bit 2).
    pub const USER: u64 = 1 << 2;
    /// Execute-Disable / No-Execute flag (`NX`, bit 63).
    pub const NO_EXECUTE: u64 = 1 << 63;

    /// Creates a PAE 4 KiB page table entry.
    #[must_use]
    pub const fn new(physical_address: u64, flags: u64) -> Self {
        Self((physical_address & 0x000F_FFFF_FFFF_F000) | (flags & 0x8000_0000_0000_0FFF))
    }

    /// Returns the mapped 4 KiB physical address.
    #[must_use]
    pub const fn physical_address(self) -> u64 {
        self.0 & 0x000F_FFFF_FFFF_F000
    }

    /// Returns whether the page is execute-disabled.
    #[must_use]
    pub const fn is_no_execute(self) -> bool {
        (self.0 & Self::NO_EXECUTE) != 0
    }
}
