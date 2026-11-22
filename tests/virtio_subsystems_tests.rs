// SPDX-License-Identifier: Apache-2.0
//! Integration and layout tests for OASIS `VirtIO` subsystem rings, block, net, console, and MMIO transport.

use core::mem::size_of;
use rover_uefi::protocols::driver::virtio::{
    VIRTIO_BLK_F_RO, VIRTIO_BLK_S_IOERR, VIRTIO_BLK_S_OK, VIRTIO_BLK_T_FLUSH, VIRTIO_BLK_T_IN,
    VIRTIO_BLK_T_OUT, VIRTIO_CONSOLE_DEVICE_READY, VIRTIO_CONSOLE_PORT_ADD,
    VIRTIO_CONSOLE_PORT_OPEN, VIRTIO_CONSOLE_RESIZE, VIRTIO_MMIO_MAGIC, VIRTIO_MMIO_MAGIC_VALUE,
    VIRTIO_MMIO_STATUS, VIRTIO_MMIO_VERSION, VIRTIO_NET_F_MAC, VIRTIO_NET_S_LINK_UP,
    VRING_AVAIL_F_NO_INTERRUPT, VRING_DESC_F_INDIRECT, VRING_DESC_F_NEXT, VRING_DESC_F_WRITE,
    VRING_USED_F_NO_NOTIFY, VirtioBlkConfig, VirtioBlkReqHeader, VirtioConsoleConfig,
    VirtioConsoleControl, VirtioMmioDevice, VirtioNetConfig, VirtioNetHdr, VirtqAvailHeader,
    VirtqDesc, VirtqPackedDesc, VirtqUsedElem, VirtqUsedHeader, packed_flags, vring_size,
};

#[test]
fn test_virtqueue_ring_structures_and_math() {
    assert_eq!(size_of::<VirtqDesc>(), 16);
    assert_eq!(size_of::<VirtqAvailHeader>(), 4);
    assert_eq!(size_of::<VirtqUsedElem>(), 8);
    assert_eq!(size_of::<VirtqUsedHeader>(), 4);
    assert_eq!(size_of::<VirtqPackedDesc>(), 16);

    assert_eq!(VRING_DESC_F_NEXT, 1);
    assert_eq!(VRING_DESC_F_WRITE, 2);
    assert_eq!(VRING_DESC_F_INDIRECT, 4);
    assert_eq!(VRING_AVAIL_F_NO_INTERRUPT, 1);
    assert_eq!(VRING_USED_F_NO_NOTIFY, 1);
    assert_eq!(packed_flags::AVAIL, 1 << 7);
    assert_eq!(packed_flags::USED, 1 << 15);

    // Test vring_size for 128 descriptors with 4096-byte alignment
    let calculated = vring_size(128, 4096);
    assert!(calculated >= 4096);
    // Descriptor table = 16 * 128 = 2048 bytes
    // Avail ring = 6 + 2 * 128 = 262 bytes
    // Total unaligned = 2310 -> padded to 4096
    // Used ring = 6 + 8 * 128 = 1030
    // Total = 4096 + 1030 = 5126
    assert_eq!(calculated, 5126);
}

#[test]
fn test_virtio_block_definitions() {
    assert_eq!(size_of::<VirtioBlkReqHeader>(), 16);
    assert_eq!(size_of::<VirtioBlkConfig>(), 33);

    let req = VirtioBlkReqHeader {
        req_type: VIRTIO_BLK_T_IN,
        reserved: 0,
        sector: 100,
    };
    let req_type = req.req_type;
    let sector = req.sector;
    assert_eq!(req_type, VIRTIO_BLK_T_IN);
    assert_eq!(sector, 100);

    assert_eq!(VIRTIO_BLK_T_OUT, 1);
    assert_eq!(VIRTIO_BLK_T_FLUSH, 4);
    assert_eq!(VIRTIO_BLK_S_OK, 0);
    assert_eq!(VIRTIO_BLK_S_IOERR, 1);
    assert_eq!(VIRTIO_BLK_F_RO, 1 << 5);
}

#[test]
fn test_virtio_net_and_console() {
    assert_eq!(size_of::<VirtioNetHdr>(), 12);
    assert_eq!(size_of::<VirtioNetConfig>(), 17);

    assert_eq!(VIRTIO_NET_F_MAC, 1 << 5);
    assert_eq!(VIRTIO_NET_S_LINK_UP, 1);

    assert_eq!(size_of::<VirtioConsoleConfig>(), 12);
    assert_eq!(size_of::<VirtioConsoleControl>(), 8);
    assert_eq!(VIRTIO_CONSOLE_DEVICE_READY, 0);
    assert_eq!(VIRTIO_CONSOLE_PORT_ADD, 1);
    assert_eq!(VIRTIO_CONSOLE_PORT_OPEN, 3);
    assert_eq!(VIRTIO_CONSOLE_RESIZE, 4);
}

#[test]
fn test_virtio_mmio_transport_and_offsets() {
    assert_eq!(VIRTIO_MMIO_MAGIC_VALUE, 0x000);
    assert_eq!(VIRTIO_MMIO_MAGIC, 0x7472_6976);
    assert_eq!(VIRTIO_MMIO_VERSION, 0x004);
    assert_eq!(VIRTIO_MMIO_STATUS, 0x070);

    let dummy_page = [0u32; 64];
    let dev = VirtioMmioDevice::new(dummy_page.as_ptr() as usize);
    assert_eq!(dev.base_addr, dummy_page.as_ptr() as usize);
}
