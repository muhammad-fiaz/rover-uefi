// SPDX-License-Identifier: Apache-2.0
//! Integration tests for x86 8042 Keyboard Controller and Q35/i440FX chipset register definitions.

use rover_uefi::arch::x86::chipset::{
    APM_CNT_PORT, APM_STS_PORT, I440FX_PAM0, I440FX_PAM1, I440FX_SMRAM, ICH9_LPC_PMBASE,
    ICH9_LPC_RCBA, PAM_ATTR_DISABLED, PAM_ATTR_READ_ONLY, PAM_ATTR_READ_WRITE, PAM_ATTR_WRITE_ONLY,
    PMBASE_OFFSET_SMI_EN, PMBASE_OFFSET_SMI_STS, PMBASE_OFFSET_TCO_RLD, PMBASE_OFFSET_TCO1_CNT,
    PMBASE_OFFSET_TCO1_STS, Q35_SMRAM, SMI_EN_APMC, SMI_EN_GBL_SMI, SMI_EN_TCO, SMI_STS_APM,
    SMI_STS_TCO, SMRAM_D_CLS, SMRAM_D_LCK, SMRAM_D_OPEN, SMRAM_G_SMRAME, encode_pam_byte,
};
use rover_uefi::arch::x86::kbc::{
    KBC_CMD_DISABLE_KEYBOARD, KBC_CMD_DISABLE_MOUSE, KBC_CMD_ENABLE_KEYBOARD, KBC_CMD_ENABLE_MOUSE,
    KBC_CMD_READ_CONFIG, KBC_CMD_SELF_TEST, KBC_CMD_SYSTEM_RESET, KBC_CMD_TEST_KEYBOARD,
    KBC_CMD_TEST_MOUSE, KBC_CMD_WRITE_CONFIG, KBC_CMD_WRITE_MOUSE, KBC_COMMAND_PORT,
    KBC_CONFIG_KBD_CLOCK_DISABLE, KBC_CONFIG_KBD_IRQ_ENABLE, KBC_CONFIG_KBD_TRANSLATION,
    KBC_CONFIG_MOUSE_CLOCK_DISABLE, KBC_CONFIG_MOUSE_IRQ_ENABLE, KBC_CONFIG_SYSTEM_FLAG,
    KBC_DATA_PORT, KBC_PORT_TEST_PASSED, KBC_SELF_TEST_PASSED, KBC_STATUS_COMMAND_DATA,
    KBC_STATUS_INPUT_FULL, KBC_STATUS_KEYBOARD_UNLOCKED, KBC_STATUS_MOUSE_OUTPUT_FULL,
    KBC_STATUS_OUTPUT_FULL, KBC_STATUS_PARITY_ERR, KBC_STATUS_PORT, KBC_STATUS_SYSTEM,
    KBC_STATUS_TIMEOUT_ERR, KbcStatus,
};

#[test]
fn test_kbc_ports_commands_and_status() {
    assert_eq!(KBC_DATA_PORT, 0x60);
    assert_eq!(KBC_STATUS_PORT, 0x64);
    assert_eq!(KBC_COMMAND_PORT, 0x64);

    assert_eq!(KBC_CMD_READ_CONFIG, 0x20);
    assert_eq!(KBC_CMD_WRITE_CONFIG, 0x60);
    assert_eq!(KBC_CMD_DISABLE_MOUSE, 0xA7);
    assert_eq!(KBC_CMD_ENABLE_MOUSE, 0xA8);
    assert_eq!(KBC_CMD_TEST_MOUSE, 0xA9);
    assert_eq!(KBC_CMD_SELF_TEST, 0xAA);
    assert_eq!(KBC_CMD_TEST_KEYBOARD, 0xAB);
    assert_eq!(KBC_CMD_DISABLE_KEYBOARD, 0xAD);
    assert_eq!(KBC_CMD_ENABLE_KEYBOARD, 0xAE);
    assert_eq!(KBC_CMD_WRITE_MOUSE, 0xD4);
    assert_eq!(KBC_CMD_SYSTEM_RESET, 0xFE);

    assert_eq!(KBC_SELF_TEST_PASSED, 0x55);
    assert_eq!(KBC_PORT_TEST_PASSED, 0x00);
    assert_eq!(KBC_STATUS_INPUT_FULL, 1 << 1);

    let status = KbcStatus(KBC_STATUS_OUTPUT_FULL | KBC_STATUS_MOUSE_OUTPUT_FULL);
    assert!(status.has_output());
    assert!(status.is_mouse_output());
    assert!(!status.is_input_full());
    assert!(!status.has_parity_error());
    assert!(!status.has_timeout_error());

    let err_status = KbcStatus(KBC_STATUS_PARITY_ERR | KBC_STATUS_TIMEOUT_ERR);
    assert!(err_status.has_parity_error());
    assert!(err_status.has_timeout_error());

    assert_eq!(
        KBC_CONFIG_KBD_IRQ_ENABLE
            | KBC_CONFIG_MOUSE_IRQ_ENABLE
            | KBC_CONFIG_SYSTEM_FLAG
            | KBC_CONFIG_KBD_CLOCK_DISABLE
            | KBC_CONFIG_MOUSE_CLOCK_DISABLE
            | KBC_CONFIG_KBD_TRANSLATION,
        0x77
    );
    assert_eq!(
        KBC_STATUS_COMMAND_DATA | KBC_STATUS_KEYBOARD_UNLOCKED | KBC_STATUS_SYSTEM,
        0x1C
    );
}

#[test]
fn test_chipset_pam_smram_and_smi_registers() {
    assert_eq!(I440FX_PAM0, 0x59);
    assert_eq!(I440FX_PAM1, 0x5A);
    assert_eq!(I440FX_SMRAM, 0x72);
    assert_eq!(Q35_SMRAM, 0x9D);

    assert_eq!(PAM_ATTR_DISABLED, 0x00);
    assert_eq!(PAM_ATTR_READ_ONLY, 0x01);
    assert_eq!(PAM_ATTR_WRITE_ONLY, 0x02);
    assert_eq!(PAM_ATTR_READ_WRITE, 0x03);

    // Test PAM byte encoding
    let pam_byte = encode_pam_byte(PAM_ATTR_READ_ONLY, PAM_ATTR_READ_WRITE);
    assert_eq!(pam_byte, 0x31);

    assert_eq!(SMRAM_G_SMRAME, 1 << 3);
    assert_eq!(SMRAM_D_LCK, 1 << 4);
    assert_eq!(SMRAM_D_CLS, 1 << 5);
    assert_eq!(SMRAM_D_OPEN, 1 << 6);

    assert_eq!(APM_CNT_PORT, 0xB2);
    assert_eq!(APM_STS_PORT, 0xB3);
    assert_eq!(ICH9_LPC_RCBA, 0xF0);
    assert_eq!(ICH9_LPC_PMBASE, 0x40);

    assert_eq!(PMBASE_OFFSET_SMI_EN, 0x30);
    assert_eq!(PMBASE_OFFSET_SMI_STS, 0x34);
    assert_eq!(SMI_EN_GBL_SMI, 1 << 0);
    assert_eq!(SMI_EN_APMC, 1 << 5);
    assert_eq!(SMI_EN_TCO, 1 << 13);
    assert_eq!(SMI_STS_APM, 1 << 5);
    assert_eq!(SMI_STS_TCO, 1 << 13);

    assert_eq!(PMBASE_OFFSET_TCO_RLD, 0x60);
    assert_eq!(PMBASE_OFFSET_TCO1_STS, 0x64);
    assert_eq!(PMBASE_OFFSET_TCO1_CNT, 0x68);
}
