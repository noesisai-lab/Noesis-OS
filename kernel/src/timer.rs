#![allow(dead_code)]

use crate::uart;

#[derive(Copy, Clone)]
pub struct TimeSnapshot {
    pub freq_hz: u64,
    pub counter: u64,
}

impl TimeSnapshot {
    pub fn ticks_to_ns(&self, ticks: u64) -> u64 {
        if self.freq_hz == 0 {
            return 0;
        }
        ticks.saturating_mul(1_000_000_000) / self.freq_hz
    }
}

#[inline(always)]
pub fn frequency_hz() -> u64 {
    let v: u64;
    unsafe { core::arch::asm!("mrs {0}, CNTFRQ_EL0", out(reg) v); }
    v
}

#[inline(always)]
pub fn counter() -> u64 {
    let v: u64;
    unsafe { core::arch::asm!("mrs {0}, CNTVCT_EL0", out(reg) v); }
    v
}

pub fn read_time_snapshot() -> TimeSnapshot {
    TimeSnapshot {
        freq_hz: frequency_hz(),
        counter: counter(),
    }
}

pub fn log_snapshot(snapshot: &TimeSnapshot) {
    uart::puts("[Noesis-OS] CNTFRQ_HZ: ");
    uart::put_u64(snapshot.freq_hz);
    uart::puts(", CNTVCT: ");
    uart::put_u64(snapshot.counter);
    uart::puts("\n");
}
