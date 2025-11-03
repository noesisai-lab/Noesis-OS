#![allow(dead_code)]

use core::arch::asm;

/// Clears the `.bss` segment to guarantee deterministic startup state.
pub unsafe fn clear_bss() {
    extern "C" {
        static mut __bss_start: u8;
        static mut __bss_end: u8;
    }

    let start = core::ptr::addr_of_mut!(__bss_start) as usize;
    let end = core::ptr::addr_of_mut!(__bss_end) as usize;
    let len = end.saturating_sub(start);
    core::ptr::write_bytes(start as *mut u8, 0, len);
}

#[inline(always)]
pub fn wait_for_event() {
    unsafe { asm!("wfe", options(nomem, nostack, preserves_flags)); }
}

#[inline(always)]
pub fn send_event() {
    unsafe { asm!("sev", options(nomem, nostack, preserves_flags)); }
}

pub fn idle_forever() -> ! {
    loop {
        wait_for_event();
    }
}
