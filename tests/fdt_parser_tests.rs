// SPDX-License-Identifier: Apache-2.0
//! Integration tests for Flattened Device Tree (FDT) parsing and decoding.

use core::mem::size_of;
use rover_uefi::base::fdt::{
    FDT_BEGIN_NODE, FDT_END, FDT_END_NODE, FDT_MAGIC, FDT_NOP, FDT_PROP, FdtError, FdtHeader,
    FdtReader, FdtReserveEntry,
};

#[test]
fn test_fdt_structures_and_magic() {
    assert_eq!(size_of::<FdtHeader>(), 40);
    assert_eq!(size_of::<FdtReserveEntry>(), 16);
    assert_eq!(FDT_MAGIC, 0xD00D_FEED);
    assert_eq!(FDT_BEGIN_NODE, 0x0000_0001);
    assert_eq!(FDT_END_NODE, 0x0000_0002);
    assert_eq!(FDT_PROP, 0x0000_0003);
    assert_eq!(FDT_NOP, 0x0000_0004);
    assert_eq!(FDT_END, 0x0000_0009);
}

#[test]
fn test_fdt_reader_rejection_of_invalid_inputs() {
    // Buffer too small
    let small_buf = [0u8; 20];
    assert_eq!(
        FdtReader::new(&small_buf).err(),
        Some(FdtError::BufferTooSmall)
    );

    // Invalid magic
    let mut bad_magic_buf = [0u8; 40];
    bad_magic_buf[0..4].copy_from_slice(&0x1234_5678u32.to_be_bytes());
    assert_eq!(
        FdtReader::new(&bad_magic_buf).err(),
        Some(FdtError::InvalidMagic)
    );
}

#[test]
fn test_fdt_mock_parsing_and_property_extraction() {
    // Construct a minimal valid FDT blob
    let mut dtb = vec![0u8; 128];

    // Header (40 bytes)
    dtb[0..4].copy_from_slice(&FDT_MAGIC.to_be_bytes());
    dtb[4..8].copy_from_slice(&128u32.to_be_bytes()); // totalsize
    dtb[8..12].copy_from_slice(&48u32.to_be_bytes()); // off_dt_struct
    dtb[12..16].copy_from_slice(&100u32.to_be_bytes()); // off_dt_strings
    dtb[16..20].copy_from_slice(&40u32.to_be_bytes()); // off_mem_rsvmap
    dtb[20..24].copy_from_slice(&17u32.to_be_bytes()); // version
    dtb[24..28].copy_from_slice(&16u32.to_be_bytes()); // last_comp_version
    dtb[28..32].copy_from_slice(&0u32.to_be_bytes()); // boot_cpuid_phys
    dtb[32..36].copy_from_slice(&28u32.to_be_bytes()); // size_dt_strings
    dtb[36..40].copy_from_slice(&52u32.to_be_bytes()); // size_dt_struct

    // Strings table at offset 100: "model\0compatible\0"
    let strings = b"model\0compatible\0";
    dtb[100..100 + strings.len()].copy_from_slice(strings);

    // Structure block at offset 48:
    // FDT_BEGIN_NODE (4)
    dtb[48..52].copy_from_slice(&FDT_BEGIN_NODE.to_be_bytes());
    // Root node name: "" (1 byte null + 3 bytes padding) -> 4 bytes
    dtb[52..56].copy_from_slice(&[0, 0, 0, 0]);
    // FDT_PROP token (4 bytes)
    dtb[56..60].copy_from_slice(&FDT_PROP.to_be_bytes());
    // val_len = 10 ("qemu,virt\0"), name_off = 0 ("model")
    let model_val = b"qemu,virt\0";
    #[allow(clippy::cast_possible_truncation)]
    let model_len = model_val.len() as u32;
    dtb[60..64].copy_from_slice(&model_len.to_be_bytes());
    dtb[64..68].copy_from_slice(&0u32.to_be_bytes());
    // value at 68..78 ("qemu,virt\0"), 10 bytes + 2 bytes pad to align to 4 bytes -> 80
    dtb[68..68 + model_val.len()].copy_from_slice(model_val);
    // FDT_END_NODE (4 bytes) at 80
    dtb[80..84].copy_from_slice(&FDT_END_NODE.to_be_bytes());
    // FDT_END at 84..88
    dtb[84..88].copy_from_slice(&FDT_END.to_be_bytes());

    let Ok(reader) = FdtReader::new(&dtb) else {
        panic!("Failed to create FdtReader from valid mock DTB");
    };

    let version = reader.header().version;
    assert_eq!(version, 17);
    assert_eq!(reader.get_string(0), Some("model"));
    assert_eq!(reader.get_string(6), Some("compatible"));

    let model_prop = reader.get_root_property("model");
    let Some(prop_bytes) = model_prop else {
        panic!("Failed to find 'model' property in root node");
    };
    assert_eq!(prop_bytes, b"qemu,virt\0");

    assert_eq!(
        FdtReader::read_u32(&[0x12, 0x34, 0x56, 0x78]),
        Some(0x1234_5678)
    );
    assert_eq!(
        FdtReader::read_u64(&[0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC, 0xDE, 0xF0]),
        Some(0x1234_5678_9ABC_DEF0)
    );
}
