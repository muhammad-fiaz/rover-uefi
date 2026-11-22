// SPDX-License-Identifier: Apache-2.0
//! Unit tests for RISC-V PLIC, CLINT, Sv48/Sv57 paging, and cache maintenance.

use core::mem::size_of;
use rover_uefi::arch::riscv::{
    CLINT_MSIP_BASE, CLINT_MTIME_OFFSET, CLINT_MTIMECMP_BASE, Clint, PLIC_CLAIM_OFFSET,
    PLIC_CONTEXT_BASE, PLIC_ENABLE_BASE, PLIC_PENDING_BASE, PLIC_PRIORITY_BASE,
    PLIC_THRESHOLD_OFFSET, Plic, RISCV_CACHE_BLOCK_SIZE, RISCV_PAGE_SIZE_512G, sv39_page_offset,
    sv39_vpn0_index, sv39_vpn1_index, sv39_vpn2_index, sv48_vpn3_index, sv57_vpn4_index,
};

#[test]
fn test_riscv_plic_and_clint_constants() {
    assert_eq!(PLIC_PRIORITY_BASE, 0x00_0000);
    assert_eq!(PLIC_PENDING_BASE, 0x00_1000);
    assert_eq!(PLIC_ENABLE_BASE, 0x00_2000);
    assert_eq!(PLIC_CONTEXT_BASE, 0x20_0000);
    assert_eq!(PLIC_THRESHOLD_OFFSET, 0x00);
    assert_eq!(PLIC_CLAIM_OFFSET, 0x04);

    assert_eq!(CLINT_MSIP_BASE, 0x0000);
    assert_eq!(CLINT_MTIMECMP_BASE, 0x4000);
    assert_eq!(CLINT_MTIME_OFFSET, 0xBFF8);

    assert_eq!(RISCV_CACHE_BLOCK_SIZE, 64);
    assert_eq!(RISCV_PAGE_SIZE_512G, 512 * 1024 * 1024 * 1024_u64);
}

#[test]
fn test_riscv_paging_vpn_indices() {
    let vaddr_sv39: usize = 0x4020_0800;
    assert_eq!(sv39_page_offset(vaddr_sv39), 0x800);
    assert_eq!(sv39_vpn0_index(vaddr_sv39), (vaddr_sv39 >> 12) & 0x1FF);
    assert_eq!(sv39_vpn1_index(vaddr_sv39), (vaddr_sv39 >> 21) & 0x1FF);
    assert_eq!(sv39_vpn2_index(vaddr_sv39), (vaddr_sv39 >> 30) & 0x1FF);

    let vaddr_64: u64 = 0x0001_8040_2010_0800;
    #[allow(clippy::cast_possible_truncation)]
    {
        assert_eq!(
            sv48_vpn3_index(vaddr_64),
            ((vaddr_64 >> 39) & 0x1FF) as usize
        );
        assert_eq!(
            sv57_vpn4_index(vaddr_64),
            ((vaddr_64 >> 48) & 0x1FF) as usize
        );
    }
}

#[test]
fn test_riscv_structures_layout() {
    assert_eq!(size_of::<Plic>(), size_of::<usize>());
    assert_eq!(size_of::<Clint>(), size_of::<usize>());
    let plic = Plic::new(0x0C00_0000);
    let clint = Clint::new(0x0200_0000);
    assert_eq!(size_of_val(&plic), size_of::<usize>());
    assert_eq!(size_of_val(&clint), size_of::<usize>());
}
