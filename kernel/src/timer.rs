#![allow(dead_code)]

use noesis_common::time::ticks_to_ns;

use crate::arch::aarch64;
use crate::uart;

const NS_PER_MS: u64 = 1_000_000;
const IDLE_POLL_INTERVAL_NS: u64 = 5_000_000; // 5 ms

#[derive(Copy, Clone)]
pub struct TimeSnapshot {
    pub freq_hz: u64,
    pub counter: u64,
}

impl TimeSnapshot {
    #[inline(always)]
    pub fn counter_ns(&self) -> u64 {
        ticks_to_ns(self.counter, self.freq_hz)
    }

    #[inline(always)]
    pub fn delta_ns(&self, later: &TimeSnapshot) -> u64 {
        let delta_ticks = later.counter.saturating_sub(self.counter);
        ticks_to_ns(delta_ticks, self.freq_hz)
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

pub fn log_delta(label: &str, earlier: &TimeSnapshot, later: &TimeSnapshot) {
    let delta = earlier.delta_ns(later);
    uart::puts("[Noesis-OS] ");
    uart::puts(label);
    uart::puts(": ");
    uart::put_u64(delta);
    uart::puts(" ns\n");
}

#[inline(always)]
pub fn now_ns() -> u64 {
    let freq = frequency_hz();
    let ticks = counter();
    ticks_to_ns(ticks, freq)
}

pub fn sleep_until(deadline_ns: u64) {
    // TODO: program CNTP/CNTV one-shot timer and enter WFI/WFE when interrupt wiring exists.
    // For now we spin with occasional WFE hints.
    loop {
        let now = now_ns();
        if now >= deadline_ns {
            break;
        }
        core::hint::spin_loop();
        aarch64::wait_for_event();
        // Wake ourselves up to avoid stalling without interrupts.
        aarch64::send_event();
    }
}

pub fn sleep_for_ns(delta_ns: u64) {
    sleep_until(now_ns().saturating_add(delta_ns));
}

pub fn sleep_for_ms(delta_ms: u64) {
    sleep_for_ns(delta_ms.saturating_mul(NS_PER_MS));
}

pub fn tickless_idle() -> ! {
    let mut next_deadline = now_ns();
    loop {
        next_deadline = next_deadline.saturating_add(IDLE_POLL_INTERVAL_NS);
        sleep_until(next_deadline);
    }
}
