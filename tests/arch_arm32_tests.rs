// SPDX-License-Identifier: Apache-2.0
//! Unit tests for ARM32 CP15 registers, MMU page table descriptors, and cache maintenance.

use core::mem::size_of;
use rover_uefi::arch::arm32::{
    Cpacr, Dacr, Sctlr, SectionDescriptor, SmallPageDescriptor, Ttbcr, first_level_type,
    vector_offset,
};

#[test]
fn test_arm32_sctlr_flags() {
    let sctlr = Sctlr(
        Sctlr::MMU_ENABLE.0
            | Sctlr::DATA_CACHE_ENABLE.0
            | Sctlr::INSTRUCTION_CACHE_ENABLE.0
            | Sctlr::HIGH_EXCEPTION_VECTORS.0,
    );
    assert!(sctlr.is_mmu_enabled());
    assert!(sctlr.is_data_cache_enabled());
    assert!(sctlr.is_instruction_cache_enabled());
    assert!(sctlr.is_high_vectors());
    assert!(!sctlr.contains(Sctlr::ALIGNMENT_CHECK));
}

#[test]
fn test_arm32_ttbcr_and_dacr() {
    let ttbcr = Ttbcr(Ttbcr::EAE.0 | 2);
    assert!(ttbcr.is_lpae_enabled());
    assert_eq!(ttbcr.boundary_size(), 2);

    let dacr = Dacr(0)
        .with_domain(0, Dacr::CLIENT)
        .with_domain(3, Dacr::MANAGER);
    assert_eq!(dacr.domain_permission(0), Dacr::CLIENT);
    assert_eq!(dacr.domain_permission(3), Dacr::MANAGER);
    assert_eq!(dacr.domain_permission(1), Dacr::NO_ACCESS);
}

#[test]
fn test_arm32_cpacr() {
    let cpacr = Cpacr(0).with_vfp_enabled();
    assert_eq!((cpacr.0 >> 20) & 0b11, Cpacr::ACCESS_FULL); // CP10
    assert_eq!((cpacr.0 >> 22) & 0b11, Cpacr::ACCESS_FULL); // CP11
}

#[test]
fn test_arm32_mmu_descriptors() {
    assert_eq!(size_of::<SectionDescriptor>(), 4);
    assert_eq!(size_of::<SmallPageDescriptor>(), 4);

    let section = SectionDescriptor::new(
        0x8000_0000,
        1,
        SectionDescriptor::BUFFERABLE
            | SectionDescriptor::CACHEABLE
            | SectionDescriptor::SHAREABLE
            | SectionDescriptor::AP_READ_ONLY,
    );
    assert_eq!(section.physical_address(), 0x8000_0000);
    assert!(section.is_shareable());
    assert!(section.is_read_only());
    assert!(!section.is_execute_never());
    assert_eq!(
        section.0 & SectionDescriptor::TYPE_MASK,
        first_level_type::SECTION
    );

    let page = SmallPageDescriptor::new(
        0x1234_5000,
        SmallPageDescriptor::CACHEABLE | SmallPageDescriptor::BUFFERABLE,
    );
    assert_eq!(page.physical_address(), 0x1234_5000);
}

#[test]
fn test_arm32_vector_offsets() {
    assert_eq!(vector_offset::RESET, 0x00);
    assert_eq!(vector_offset::UNDEFINED_INSTRUCTION, 0x04);
    assert_eq!(vector_offset::SOFTWARE_INTERRUPT, 0x08);
    assert_eq!(vector_offset::PREFETCH_ABORT, 0x0C);
    assert_eq!(vector_offset::DATA_ABORT, 0x10);
    assert_eq!(vector_offset::IRQ, 0x18);
    assert_eq!(vector_offset::FIQ, 0x1C);
}
