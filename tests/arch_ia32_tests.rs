// SPDX-License-Identifier: Apache-2.0
//! Unit tests for IA-32 control registers, paging, and descriptors.

use core::mem::size_of;
use rover_uefi::arch::ia32::{
    Cr0Flags, Cr4Flags, GateDescriptor32, Pde32, Pte32, PtePae, SegmentDescriptor32,
    TaskStateSegment32, pde_index_32, pte_index_32,
};

#[test]
fn test_ia32_cr0_and_cr4() {
    let cr0 =
        Cr0Flags(Cr0Flags::PROTECTION_ENABLE.0 | Cr0Flags::PAGING.0 | Cr0Flags::WRITE_PROTECT.0);
    assert!(cr0.is_protected_mode());
    assert!(cr0.is_paging_enabled());
    assert!(cr0.is_write_protect());
    assert!(!cr0.contains(Cr0Flags::EMULATION));

    let cr4 = Cr4Flags(Cr4Flags::PAE.0 | Cr4Flags::PSE.0);
    assert!(cr4.is_pae_enabled());
    assert!(cr4.is_pse_enabled());
    assert!(!cr4.contains(Cr4Flags::SMEP));
}

#[test]
fn test_ia32_paging_structures() {
    assert_eq!(size_of::<Pte32>(), 4);
    assert_eq!(size_of::<Pde32>(), 4);
    assert_eq!(size_of::<PtePae>(), 8);

    let pte = Pte32::new(0x0040_0000, Pte32::PRESENT | Pte32::WRITABLE);
    assert_eq!(pte.physical_address(), 0x0040_0000);
    assert!(pte.is_present());
    assert!(pte.is_writable());

    let pde_4m = Pde32::new_4m_page(0x0080_0000, Pde32::PRESENT | Pde32::WRITABLE);
    assert!(pde_4m.is_4m_page());
    assert!(pde_4m.is_present());

    let vaddr = 0x8004_1000;
    assert_eq!(pde_index_32(vaddr), 512);
    assert_eq!(pte_index_32(vaddr), 65);

    let pte_pae = PtePae::new(0x1_0000_0000, PtePae::PRESENT | PtePae::NO_EXECUTE);
    assert_eq!(pte_pae.physical_address(), 0x1_0000_0000);
    assert!(pte_pae.is_no_execute());
}

#[test]
fn test_ia32_descriptors_and_tss() {
    assert_eq!(size_of::<SegmentDescriptor32>(), 8);
    assert_eq!(size_of::<GateDescriptor32>(), 8);
    assert_eq!(size_of::<TaskStateSegment32>(), 104);

    let code_seg = SegmentDescriptor32::new_flat_32(true, false, false);
    assert_ne!(code_seg.raw_high, 0);

    let gate = GateDescriptor32::new_interrupt_gate(0x08, 0x0010_2000, 0);
    assert_eq!(gate.selector, 0x08);
    assert_eq!(gate.offset(), 0x0010_2000);
    assert!(gate.is_present());
}
