//! # `LoongArch` 64-bit Architecture
//!
//! Architectural general registers, control status registers (CSRs),
//! memory barriers, cache maintenance, IOCSR accesses, paging, and exception contexts
//! for `LoongArch64` firmware environments.

pub mod barrier;
pub mod cache;
pub mod csr;
pub mod iocsr;
pub mod paging;

pub use barrier::{DBAR_ANY, DBAR_SYNC, dbar, ibar};
pub use cache::{
    CACOP_HIT_INVAL_D, CACOP_HIT_INVAL_I, CACOP_HIT_WB_INVAL_D, LOONGARCH64_CACHE_LINE_SIZE, cacop,
    invalidate_instruction_cache_range, writeback_invalidate_data_cache_range,
};
pub use csr::{
    CSR_ASID, CSR_BADI, CSR_BADV, CSR_CPUID, CSR_CRMD, CSR_ECFG, CSR_EENTRY, CSR_ERA, CSR_ESTAT,
    CSR_EUEN, CSR_PGD, CSR_PGDH, CSR_PGDL, CSR_PRMD, CSR_TCFG, CSR_TICLR, CSR_TID, CSR_TLBEHI,
    CSR_TLBELO0, CSR_TLBELO1, CSR_TLBIDX, CSR_TVAL, Crmd, Tcfg, csr_read, csr_write,
};
pub use iocsr::{
    IOCSR_CPUNAME, IOCSR_EXTIOI_EN_BASE, IOCSR_EXTIOI_ISR_BASE, IOCSR_EXTIOI_ROUTE_BASE,
    IOCSR_FEATURES, IOCSR_NODECNT, IOCSR_VENDOR, iocsr_read32, iocsr_read64, iocsr_write32,
    iocsr_write64,
};
pub use paging::{
    LOONGARCH64_PAGE_SIZE_1G, LOONGARCH64_PAGE_SIZE_2M, LOONGARCH64_PAGE_SIZE_4K, LoongArchPte,
    invtlb_all, invtlb_vaddr,
};

/// `LoongArch` 64-bit general purpose and control registers at exception entry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct LoongArch64ExceptionContext {
    /// R0 (constant zero) through R31 general-purpose registers.
    pub r: [u64; 32],
    /// Current Mode information (CRMD).
    pub crmd: u64,
    /// Previous Mode information (PRMD).
    pub prmd: u64,
    /// Extended User Enable (EUEN).
    pub euen: u64,
    /// Exception Configuration (ECFG).
    pub ecfg: u64,
    /// Exception Status (ESTAT).
    pub estat: u64,
    /// Exception Return Address (ERA).
    pub era: u64,
    /// Bad Virtual Address (BADV).
    pub badv: u64,
    /// Bad Instruction (BADI).
    pub badi: u64,
}

impl LoongArch64ExceptionContext {
    /// Returns the exception code (ECODE) from the ESTAT register.
    #[must_use]
    pub const fn exception_code(&self) -> u32 {
        ((self.estat >> 16) & 0x3F) as u32
    }

    /// Returns the sub-exception code (ESUBCODE) from the ESTAT register.
    #[must_use]
    pub const fn sub_exception_code(&self) -> u32 {
        ((self.estat >> 22) & 0x1FF) as u32
    }
}
