#![no_std]

pub mod arch;
pub mod actor;
pub mod mmu;
pub mod uart;
pub mod timer;
pub mod sched;
pub mod queue;
pub mod region;
pub mod syscall;
pub mod net_virtio;
pub mod blk_virtio;
pub mod trace;

use arch::aarch64;
use crate::timer::TimeSnapshot;
use crate::blk_virtio;
use crate::net_virtio;

/// Core kernel entry invoked from the architecture bootstrap.
pub fn kernel_entry() -> ! {
    unsafe { aarch64::clear_bss(); }
    uart::init();

    uart::puts("\n[Noesis-OS] boot...\n");

    let boot_t0 = timer::read_time_snapshot();
    timer::log_snapshot(&boot_t0);

    timer::sleep_for_ms(1);
    let boot_t1 = timer::read_time_snapshot();
    timer::log_delta("BOOT_DELTA", &boot_t0, &boot_t1);

    if !crate::region::boot_selftest() {
        panic_handler();
    }

    sched::boot_selftest();

    if !crate::queue::boot_selftest() {
        panic_handler();
    }

    unsafe {
        if let Err(e) = blk_virtio::init() {
            uart::puts("[Noesis-OS] virtio-blk init failed: ");
            uart::put_u64(e as u64);
            uart::puts("\n");
        }
        if let Err(e) = net_virtio::init() {
            uart::puts("[Noesis-OS] virtio-net init failed: ");
            uart::put_u64(e as u64);
            uart::puts("\n");
        }
    }

    timer::tickless_idle();
}

/// Shared panic path so other crates can reuse the kernel's UART.
pub fn panic_handler() -> ! {
    uart::puts("[Noesis-OS] panic!\n");
    aarch64::idle_forever();
}

/// Simple boot-time telemetry snapshot structure that can be shared with tests.
pub fn boot_snapshot() -> TimeSnapshot {
    timer::read_time_snapshot()
}
