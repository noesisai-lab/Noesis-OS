#[inline(always)]
pub unsafe fn cntfrq() -> u64 {
    let v: u64;
    core::arch::asm!("mrs {0}, CNTFRQ_EL0", out(reg) v);
    v
}

#[inline(always)]
pub unsafe fn cntvct() -> u64 {
    let v: u64;
    core::arch::asm!("mrs {0}, CNTVCT_EL0", out(reg) v);
    v
}
