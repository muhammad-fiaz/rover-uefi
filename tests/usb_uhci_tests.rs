// SPDX-License-Identifier: Apache-2.0
//! Unit tests for Universal Host Controller Interface (UHCI 1.1) structures and packet tokens.

use core::mem::size_of;
use rover_uefi::protocols::usb::uhci::{
    UHCI_CMD_HC_RESET, UHCI_CMD_RUN_STOP, UHCI_FRAME_LIST_ENTRIES, UHCI_PID_IN, UHCI_PID_OUT,
    UHCI_PID_SETUP, UHCI_PORT_CONNECTED, UHCI_PORT_ENABLE, UHCI_PORT_RESET, UhciFrameListPointer,
    UhciQh, UhciTd, UhciTdConfig,
};

#[test]
fn test_uhci_constants() {
    assert_eq!(UHCI_FRAME_LIST_ENTRIES, 1024);
    assert_eq!(UHCI_CMD_RUN_STOP, 1 << 0);
    assert_eq!(UHCI_CMD_HC_RESET, 1 << 1);
    assert_eq!(UHCI_PORT_CONNECTED, 1 << 0);
    assert_eq!(UHCI_PORT_ENABLE, 1 << 2);
    assert_eq!(UHCI_PORT_RESET, 1 << 9);
    assert_eq!(UHCI_PID_SETUP, 0x2D);
    assert_eq!(UHCI_PID_IN, 0x69);
    assert_eq!(UHCI_PID_OUT, 0xE1);
}

#[test]
fn test_uhci_frame_list_pointer() {
    assert_eq!(size_of::<UhciFrameListPointer>(), 4);

    let term = UhciFrameListPointer::terminate();
    assert!(term.is_terminated());

    let td_ptr = UhciFrameListPointer::from_td(0x0010_0000);
    assert!(!td_ptr.is_terminated());
    assert!(!td_ptr.is_queue_head());
    assert_eq!(td_ptr.physical_address(), 0x0010_0000);

    let qh_ptr = UhciFrameListPointer::from_qh(0x0020_0000);
    assert!(!qh_ptr.is_terminated());
    assert!(qh_ptr.is_queue_head());
    assert_eq!(qh_ptr.physical_address(), 0x0020_0000);
}

#[test]
fn test_uhci_td_and_qh() {
    assert_eq!(size_of::<UhciTd>(), 32);
    assert_eq!(size_of::<UhciQh>(), 16);

    let mut td = UhciTd::default();
    let config = UhciTdConfig {
        pid: UHCI_PID_SETUP,
        device_addr: 1,
        endpoint: 0,
        data_toggle: false,
        buffer_phys: 0x0030_0000,
        buffer_len: 8,
        is_low_speed: false,
        ioc: true,
    };
    td.setup(Some(0x0010_1000), &config);

    assert!(td.is_active());
    assert!(!td.has_error());
    assert_eq!(td.link_ptr, 0x0010_1000);
    assert_eq!(td.buffer_ptr, 0x0030_0000);

    let mut qh = UhciQh::new();
    qh.set_next_qh(Some(0x0020_1000));
    qh.set_element_td(Some(0x0010_0000));
    assert_eq!(qh.head_link & 0xFFFF_FFF0, 0x0020_1000);
    assert_eq!(qh.element_link & 0xFFFF_FFF0, 0x0010_0000);
}
