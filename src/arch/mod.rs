//! # Architecture abstraction
//!
//! The native description of the processor architectures that the
//! firmware interfaces can run on.
//!
//! The module is split in two layers.
//!
//! The `common` layer holds the primitives that every
//! architecture shares: the volatile accesses to device
//! registers, the monotonic time source and the description of
//! the buffers that a device transfers directly.
//!
//! The `x86`, `arm64` and `riscv` layers describe one
//! architecture each. They hold the register layouts of the
//! interrupt controllers, the processor identification and the
//! register images of a taken exception.
//!
//! The architecture layers are always compiled, so that their
//! descriptions can be inspected and tested on any host. Only
//! the part that executes a privileged instruction is restricted
//! to the architecture that defines it.

pub mod arm32;
pub mod arm64;
pub mod common;
pub mod ia32;
pub mod loongarch64;
pub mod riscv;
pub mod x86;

pub use arm32::{Arm32Registers, Sctlr, SectionDescriptor, SmallPageDescriptor};
pub use arm64::context::{ExceptionClass, ExceptionContext, ExceptionSource};
pub use arm64::gic::{GicCpuInterface, GicDistributor, GicVersion};
pub use common::dma::{
    DMA_MAX_SEGMENTS, DMA_MIN_ALIGNMENT, DMA_PAGE_ALIGNMENT, DmaBuffer, DmaDirection, DmaError,
    DmaSegment, DmaSegmentList,
};
pub use common::timer::{
    MILLIS_PER_SEC, MonotonicTimer, NANOS_PER_HOUR, NANOS_PER_MICRO, NANOS_PER_MILLI,
    NANOS_PER_MINUTE, NANOS_PER_SEC, TickAccumulator, Timer, TimerError,
};
pub use ia32::{
    Cr0Flags, GateDescriptor32, Ia32ExceptionContext, Ia32SegmentSelectors, SegmentDescriptor32,
    TaskStateSegment32,
};
pub use loongarch64::{LoongArch64ExceptionContext, LoongArchPte, Tcfg};
pub use riscv::context::{TrapCause, TrapContext};
pub use riscv::sbi::{SbiEcall, SbiError, SbiRet};
pub use riscv::{Clint, Plic, RiscvPte, RiscvPteFlags};
pub use x86::apic::{
    DeliveryMode, DestinationMode, DestinationShorthand, IoApic, IoApicRedirection,
    IoInterruptVector, IpiRequest, IrqRoutingEntry, IrqSource, LocalApic, Polarity, TriggerMode,
};
pub use x86::chipset::{
    APM_CNT_PORT, APM_STS_PORT, I440FX_PAM0, I440FX_PAM1, I440FX_PAM2, I440FX_PAM3, I440FX_PAM4,
    I440FX_PAM5, I440FX_PAM6, I440FX_SMRAM, ICH9_LPC_PMBASE, ICH9_LPC_RCBA, PAM_ATTR_DISABLED,
    PAM_ATTR_READ_ONLY, PAM_ATTR_READ_WRITE, PAM_ATTR_WRITE_ONLY, PMBASE_OFFSET_SMI_EN,
    PMBASE_OFFSET_SMI_STS, PMBASE_OFFSET_TCO_RLD, PMBASE_OFFSET_TCO1_CNT, PMBASE_OFFSET_TCO1_STS,
    Q35_SMRAM, SMI_EN_APMC, SMI_EN_GBL_SMI, SMI_EN_TCO, SMI_STS_APM, SMI_STS_TCO, SMRAM_D_CLS,
    SMRAM_D_LCK, SMRAM_D_OPEN, SMRAM_G_SMRAME, encode_pam_byte,
};
pub use x86::context::{
    EXCEPTION_VECTOR_DOUBLE_FAULT, EXCEPTION_VECTOR_GENERAL_PROTECTION_FAULT,
    EXCEPTION_VECTOR_PAGE_FAULT, GeneralRegisters, InterruptContext, SegmentSelectors,
    SystemContext,
};
pub use x86::cpuid::{CpuInfo, Cpuid, CpuidResult, HostCpuid, StubCpuid};
pub use x86::kbc::{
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
