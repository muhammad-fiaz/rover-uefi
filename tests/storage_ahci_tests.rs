// SPDX-License-Identifier: Apache-2.0
//! Unit tests for Serial ATA AHCI 1.3.1 structures, FIS types, and registers.

use core::mem::size_of;
use rover_uefi::protocols::storage::ahci::{
    AHCI_MAX_COMMAND_SLOTS, AHCI_MAX_PORTS, AHCI_PORT_CMD_FRE, AHCI_PORT_CMD_ST, AHCI_SIG_ATAPI,
    AHCI_SIG_SATA, AhciCommandHeader, AhciPort, AhciPrdtEntry, AhciReceivedFis, FIS_TYPE_REG_D2H,
    FIS_TYPE_REG_H2D, FisRegD2H, FisRegH2D,
};

#[test]
fn test_ahci_constants() {
    assert_eq!(AHCI_MAX_PORTS, 32);
    assert_eq!(AHCI_MAX_COMMAND_SLOTS, 32);
    assert_eq!(AHCI_SIG_SATA, 0x0000_0101);
    assert_eq!(AHCI_SIG_ATAPI, 0xEB14_0101);
    assert_eq!(AHCI_PORT_CMD_ST, 1 << 0);
    assert_eq!(AHCI_PORT_CMD_FRE, 1 << 4);
}

#[test]
fn test_ahci_fis_h2d_and_d2h() {
    assert_eq!(size_of::<FisRegH2D>(), 20);
    assert_eq!(size_of::<FisRegD2H>(), 20);

    let fis_h2d = FisRegH2D::new(0x25, 0x0000_1234_5678, 64);
    assert_eq!(fis_h2d.fis_type, FIS_TYPE_REG_H2D);
    assert_eq!(fis_h2d.command, 0x25); // READ DMA EXT
    assert_eq!(fis_h2d.lba(), 0x0000_1234_5678);
    assert_eq!(fis_h2d.sector_count(), 64);

    let mut fis_d2h = FisRegD2H {
        fis_type: FIS_TYPE_REG_D2H,
        status: 0x50, // Device ready, seek complete
        error: 0,
        ..Default::default()
    };
    assert!(!fis_d2h.has_error());
    assert!(!fis_d2h.is_busy());

    fis_d2h.status = 0x81; // Busy and Error
    assert!(fis_d2h.has_error());
    assert!(fis_d2h.is_busy());
}

#[test]
fn test_ahci_prdt_and_command_header() {
    assert_eq!(size_of::<AhciPrdtEntry>(), 16);
    assert_eq!(size_of::<AhciCommandHeader>(), 32);
    assert_eq!(size_of::<AhciReceivedFis>(), 256);

    let prdt = AhciPrdtEntry::new(0x1_0000_2000, 4096, true);
    assert_eq!(prdt.physical_address(), 0x1_0000_2000);
    assert_eq!(prdt.byte_count(), 4096);
    assert!(prdt.is_ioc());

    let mut cmd_hdr = AhciCommandHeader::default();
    cmd_hdr.setup(0x2_0000_0000, 5, 8, true, false);
    assert_eq!(cmd_hdr.prdt_length(), 8);
    assert!(cmd_hdr.is_write());
    assert_eq!(cmd_hdr.ctba, 0);
    assert_eq!(cmd_hdr.ctbau, 2);
}

#[test]
fn test_ahci_port_wrapper() {
    let port = AhciPort::new(0xFE00_0100);
    assert_eq!(size_of_val(&port), size_of::<usize>());
}
