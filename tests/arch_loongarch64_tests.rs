// SPDX-License-Identifier: Apache-2.0
//! Unit tests for `LoongArch64` barriers, cache, IOCSR, paging, and timer configuration.

use core::mem::size_of;
use rover_uefi::arch::loongarch64::{
    CACOP_HIT_INVAL_D, CACOP_HIT_INVAL_I, CSR_TCFG, CSR_TID, DBAR_ANY, DBAR_SYNC,
    IOCSR_EXTIOI_EN_BASE, IOCSR_FEATURES, LoongArchPte, Tcfg,
};

#[test]
fn test_loongarch64_constants_and_barriers() {
    assert_eq!(DBAR_ANY, 0);
    assert_eq!(DBAR_SYNC, 1);
    assert_eq!(CACOP_HIT_INVAL_I, 0x00);
    assert_eq!(CACOP_HIT_INVAL_D, 0x01);
    assert_eq!(IOCSR_FEATURES, 0x0000);
    assert_eq!(IOCSR_EXTIOI_EN_BASE, 0x1600);
    assert_eq!(CSR_TID, 0x40);
    assert_eq!(CSR_TCFG, 0x41);
}

#[test]
fn test_loongarch64_paging_pte() {
    assert_eq!(size_of::<LoongArchPte>(), 8);

    let pte = LoongArchPte::new(
        0x1000_0000,
        LoongArchPte::VALID | LoongArchPte::WRITABLE | LoongArchPte::MAT_CACHED,
    );
    assert!(pte.is_valid());
    assert!(pte.is_writable());
    assert!(!pte.is_no_execute());
    assert_eq!(pte.physical_address(), 0x1000_0000);
}

#[test]
fn test_loongarch64_timer_config() {
    let tcfg = Tcfg::new(10000, true);
    assert!(tcfg.is_enabled());
    assert!(tcfg.is_periodic());

    let oneshot = Tcfg::new(5000, false);
    assert!(oneshot.is_enabled());
    assert!(!oneshot.is_periodic());
}
