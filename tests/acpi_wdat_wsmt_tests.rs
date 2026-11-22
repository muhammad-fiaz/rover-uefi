// SPDX-License-Identifier: Apache-2.0
//! Unit tests for ACPI WDAT and WSMT table parsing and flags.

use rover_uefi::protocols::acpi::checksum::acpi_checksum_ok;
use rover_uefi::protocols::acpi::wdat::{
    parse_wdat, parse_wdat_instruction, wdat_action, wdat_flags,
};
use rover_uefi::protocols::acpi::wsmt::{parse_wsmt, wsmt_flags};

fn compute_checksum(bytes: &[u8]) -> u8 {
    let sum: u8 = bytes.iter().fold(0u8, |acc, &x| acc.wrapping_add(x));
    (!sum).wrapping_add(1)
}

#[test]
fn test_acpi_wsmt_parsing() {
    let mut buffer = vec![0u8; 40];
    buffer[0..4].copy_from_slice(b"WSMT");
    buffer[4..8].copy_from_slice(&40u32.to_le_bytes());
    buffer[8] = 1; // revision
    buffer[9] = 0; // checksum placeholder
    buffer[10..16].copy_from_slice(b"ROVER ");
    buffer[16..24].copy_from_slice(b"UEFITABL");
    buffer[24..28].copy_from_slice(&1u32.to_le_bytes());
    buffer[28..32].copy_from_slice(b"ROVR");
    buffer[32..36].copy_from_slice(&1u32.to_le_bytes());

    // Protection flags: FIXED_COMM_BUFFERS | COMM_BUFFER_NESTED_PTR_PROTECTION | SYSTEM_RESOURCE_PROTECTION
    let flags = wsmt_flags::FIXED_COMM_BUFFERS
        | wsmt_flags::COMM_BUFFER_NESTED_PTR_PROTECTION
        | wsmt_flags::SYSTEM_RESOURCE_PROTECTION;
    buffer[36..40].copy_from_slice(&flags.to_le_bytes());

    buffer[9] = compute_checksum(&buffer);
    assert!(acpi_checksum_ok(&buffer));

    let Some(info) = parse_wsmt(&buffer) else {
        panic!("valid WSMT parse");
    };
    assert!(info.has_fixed_comm_buffers());
    assert!(info.has_nested_ptr_protection());
    assert!(info.has_system_resource_protection());
}

#[test]
fn test_acpi_wdat_parsing() {
    let mut buffer = vec![0u8; 96]; // 36 header + 32 watchdog header + 28 1 instruction
    buffer[0..4].copy_from_slice(b"WDAT");
    buffer[4..8].copy_from_slice(&96u32.to_le_bytes());
    buffer[8] = 1; // revision
    buffer[9] = 0; // checksum
    buffer[10..16].copy_from_slice(b"ROVER ");
    buffer[16..24].copy_from_slice(b"UEFITABL");
    buffer[24..28].copy_from_slice(&1u32.to_le_bytes());
    buffer[28..32].copy_from_slice(b"ROVR");
    buffer[32..36].copy_from_slice(&1u32.to_le_bytes());

    // Watchdog header
    buffer[36..40].copy_from_slice(&32u32.to_le_bytes()); // header length
    buffer[40..42].copy_from_slice(&0u16.to_le_bytes()); // pci segment
    buffer[42] = 0; // pci bus
    buffer[43] = 31; // pci dev
    buffer[44] = 2; // pci func
    buffer[48..52].copy_from_slice(&1000u32.to_le_bytes()); // timer period (ms)
    buffer[52..56].copy_from_slice(&65535u32.to_le_bytes()); // max countdown
    buffer[56..60].copy_from_slice(&1u32.to_le_bytes()); // min countdown
    buffer[60] = 1; // flags: enabled
    buffer[64..68].copy_from_slice(&1u32.to_le_bytes()); // number of entries

    // Instruction entry 0
    buffer[68] = wdat_action::RESET;
    buffer[69] = wdat_flags::WRITE_VALUE;
    buffer[72] = 1; // System I/O space
    buffer[73] = 16; // 16-bit register
    buffer[74] = 0; // bit offset
    buffer[75] = 2; // Word access
    buffer[76..84].copy_from_slice(&0x1800u64.to_le_bytes()); // I/O port 0x1800
    buffer[84..88].copy_from_slice(&0x0001u32.to_le_bytes()); // value
    buffer[88..92].copy_from_slice(&0xFFFFu32.to_le_bytes()); // mask

    buffer[9] = compute_checksum(&buffer);
    assert!(acpi_checksum_ok(&buffer));

    let Some(info) = parse_wdat(&buffer) else {
        panic!("valid WDAT parse");
    };
    assert_eq!(info.timer_period, 1000);
    assert_eq!(info.max_countdown, 65535);
    assert_eq!(info.min_countdown, 1);
    assert_eq!(info.pci_device, 31);
    assert_eq!(info.entry_count, 1);

    let Some(instr) = parse_wdat_instruction(&buffer, 0) else {
        panic!("valid instruction parse");
    };
    assert_eq!(instr.action, wdat_action::RESET);
    assert_eq!(instr.instruction_flags, wdat_flags::WRITE_VALUE);
    assert_eq!(instr.address_space_id, 1);
    assert_eq!(instr.address, 0x1800);
    assert_eq!(instr.value, 0x0001);
}
