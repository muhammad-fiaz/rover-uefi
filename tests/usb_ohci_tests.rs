// SPDX-License-Identifier: Apache-2.0
//! Unit tests for Open Host Controller Interface (OHCI 1.0a) structures and descriptors.

use core::mem::size_of;
use rover_uefi::protocols::usb::ohci::{
    OHCI_CC_NO_ERROR, OHCI_CC_STALLED, OHCI_CTRL_BULK_LIST_ENABLE, OHCI_CTRL_CONTROL_LIST_ENABLE,
    OHCI_CTRL_HCFS_OPERATIONAL, OHCI_CTRL_PERIODIC_LIST_ENABLE, OHCI_DIR_OUT, OHCI_GTD_PID_SETUP,
    OhciController, OhciEd, OhciEdConfig, OhciGtd, OhciHcca,
};

#[test]
fn test_ohci_constants() {
    assert_eq!(OHCI_CTRL_PERIODIC_LIST_ENABLE, 1 << 2);
    assert_eq!(OHCI_CTRL_CONTROL_LIST_ENABLE, 1 << 4);
    assert_eq!(OHCI_CTRL_BULK_LIST_ENABLE, 1 << 5);
    assert_eq!(OHCI_CTRL_HCFS_OPERATIONAL, 0x02 << 6);
    assert_eq!(OHCI_CC_NO_ERROR, 0x0);
    assert_eq!(OHCI_CC_STALLED, 0x4);
}

#[test]
fn test_ohci_hcca_layout() {
    assert_eq!(size_of::<OhciHcca>(), 256);

    let hcca = OhciHcca {
        frame_number: 1234,
        done_head: 0x0040_0000,
        ..Default::default()
    };
    assert_eq!(hcca.frame_number, 1234);
    assert_eq!(hcca.done_head, 0x0040_0000);
}

#[test]
fn test_ohci_ed_and_gtd() {
    assert_eq!(size_of::<OhciEd>(), 16);
    assert_eq!(size_of::<OhciGtd>(), 16);

    let mut ed = OhciEd::default();
    let config = OhciEdConfig {
        func_addr: 2,
        endpoint: 1,
        direction: OHCI_DIR_OUT,
        is_low_speed: false,
        max_packet_size: 64,
        td_head_phys: 0x0010_0000,
        td_tail_phys: 0x0010_1000,
    };
    ed.setup(&config);
    assert!(!ed.is_halted());
    assert_eq!(ed.head_ptr, 0x0010_0000);
    assert_eq!(ed.tail_ptr, 0x0010_1000);

    let mut gtd = OhciGtd::default();
    gtd.setup(
        OHCI_GTD_PID_SETUP,
        0x0020_0000,
        8,
        OhciGtd::TOGGLE_DATA0,
        true,
    );
    assert_eq!(gtd.current_buffer_ptr, 0x0020_0000);
    assert_eq!(gtd.buffer_end, 0x0020_0007);
    assert_eq!(gtd.condition_code(), 0x0F); // Not Accessed

    gtd.flags = (gtd.flags & 0x0FFF_FFFF) | (u32::from(OHCI_CC_NO_ERROR) << 28);
    assert!(gtd.is_success());
}

#[test]
fn test_ohci_controller_wrapper() {
    let hc = OhciController::new(0xFEE0_0000);
    assert_eq!(size_of_val(&hc), size_of::<usize>());
}
