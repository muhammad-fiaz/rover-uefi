// SPDX-License-Identifier: Apache-2.0
//! # 8042 Keyboard and Auxiliary Controller (KBC / PS/2)
//!
//! Provides I/O port constants, command definitions, status bitfields, and
//! controller initialization routines for legacy PC and virtual machine PS/2 devices.

/// KBC Data I/O port (read output buffer, write input buffer / device).
pub const KBC_DATA_PORT: u16 = 0x60;
/// KBC Status register I/O port (read-only).
pub const KBC_STATUS_PORT: u16 = 0x64;
/// KBC Command register I/O port (write-only).
pub const KBC_COMMAND_PORT: u16 = 0x64;

/// Status bit 0: Output buffer full (data available to read from port 0x60).
pub const KBC_STATUS_OUTPUT_FULL: u8 = 1 << 0;
/// Status bit 1: Input buffer full (controller busy processing data).
pub const KBC_STATUS_INPUT_FULL: u8 = 1 << 1;
/// Status bit 2: System flag (set to 1 after successful power-on self test).
pub const KBC_STATUS_SYSTEM: u8 = 1 << 2;
/// Status bit 3: Command/data flag (0 = data written to port 0x60, 1 = command written to 0x64).
pub const KBC_STATUS_COMMAND_DATA: u8 = 1 << 3;
/// Status bit 4: Keyboard lock state (0 = locked, 1 = unlocked).
pub const KBC_STATUS_KEYBOARD_UNLOCKED: u8 = 1 << 4;
/// Status bit 5: Auxiliary device (mouse) output buffer full.
pub const KBC_STATUS_MOUSE_OUTPUT_FULL: u8 = 1 << 5;
/// Status bit 6: General timeout error.
pub const KBC_STATUS_TIMEOUT_ERR: u8 = 1 << 6;
/// Status bit 7: Parity error on last transmission.
pub const KBC_STATUS_PARITY_ERR: u8 = 1 << 7;

/// Command: Read Controller Configuration Byte.
pub const KBC_CMD_READ_CONFIG: u8 = 0x20;
/// Command: Write Controller Configuration Byte.
pub const KBC_CMD_WRITE_CONFIG: u8 = 0x60;
/// Command: Disable second PS/2 port (mouse).
pub const KBC_CMD_DISABLE_MOUSE: u8 = 0xA7;
/// Command: Enable second PS/2 port (mouse).
pub const KBC_CMD_ENABLE_MOUSE: u8 = 0xA8;
/// Command: Test second PS/2 port (mouse).
pub const KBC_CMD_TEST_MOUSE: u8 = 0xA9;
/// Command: Perform Controller Self-Test (returns 0x55 on success).
pub const KBC_CMD_SELF_TEST: u8 = 0xAA;
/// Command: Test first PS/2 port (keyboard).
pub const KBC_CMD_TEST_KEYBOARD: u8 = 0xAB;
/// Command: Disable first PS/2 port (keyboard).
pub const KBC_CMD_DISABLE_KEYBOARD: u8 = 0xAD;
/// Command: Enable first PS/2 port (keyboard).
pub const KBC_CMD_ENABLE_KEYBOARD: u8 = 0xAE;
/// Command: Write next byte to second PS/2 port (mouse).
pub const KBC_CMD_WRITE_MOUSE: u8 = 0xD4;
/// Command: Pulse output line 0 (pulse reset line / system reset).
pub const KBC_CMD_SYSTEM_RESET: u8 = 0xFE;

/// Self-test response indicating test passed.
pub const KBC_SELF_TEST_PASSED: u8 = 0x55;
/// Port test response indicating port passed.
pub const KBC_PORT_TEST_PASSED: u8 = 0x00;

/// Controller Configuration Byte: First PS/2 port interrupt enabled (IRQ1).
pub const KBC_CONFIG_KBD_IRQ_ENABLE: u8 = 1 << 0;
/// Controller Configuration Byte: Second PS/2 port interrupt enabled (IRQ12).
pub const KBC_CONFIG_MOUSE_IRQ_ENABLE: u8 = 1 << 1;
/// Controller Configuration Byte: System flag.
pub const KBC_CONFIG_SYSTEM_FLAG: u8 = 1 << 2;
/// Controller Configuration Byte: First PS/2 port clock disabled.
pub const KBC_CONFIG_KBD_CLOCK_DISABLE: u8 = 1 << 4;
/// Controller Configuration Byte: Second PS/2 port clock disabled.
pub const KBC_CONFIG_MOUSE_CLOCK_DISABLE: u8 = 1 << 5;
/// Controller Configuration Byte: First PS/2 port translation enabled (Scancode Set 1).
pub const KBC_CONFIG_KBD_TRANSLATION: u8 = 1 << 6;

/// High-level 8042 Keyboard Controller status abstraction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KbcStatus(pub u8);

impl KbcStatus {
    /// Returns `true` if output buffer has unread data waiting for the host.
    #[must_use]
    pub const fn has_output(&self) -> bool {
        (self.0 & KBC_STATUS_OUTPUT_FULL) != 0
    }

    /// Returns `true` if input buffer is full (host should wait before writing).
    #[must_use]
    pub const fn is_input_full(&self) -> bool {
        (self.0 & KBC_STATUS_INPUT_FULL) != 0
    }

    /// Returns `true` if output buffer belongs to the auxiliary (mouse) device.
    #[must_use]
    pub const fn is_mouse_output(&self) -> bool {
        (self.0 & KBC_STATUS_MOUSE_OUTPUT_FULL) != 0
    }

    /// Returns `true` if a parity error occurred.
    #[must_use]
    pub const fn has_parity_error(&self) -> bool {
        (self.0 & KBC_STATUS_PARITY_ERR) != 0
    }

    /// Returns `true` if a timeout error occurred.
    #[must_use]
    pub const fn has_timeout_error(&self) -> bool {
        (self.0 & KBC_STATUS_TIMEOUT_ERR) != 0
    }
}
