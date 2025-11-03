#![no_std]
#![no_main]

use core::arch::global_asm;

global_asm!(include_str!("start.S"));

mod entry;
mod uart;
mod timer;

use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    // Minimal panic: try to print, then halt
    unsafe { uart::puts("[Noesis-OS] panic!\n"); }
    loop { unsafe { core::arch::asm!("wfe"); } }
}

// kmain is invoked by start.S after setting SP
#[no_mangle]
pub extern "C" fn kmain() -> ! {
    // Zero .bss for deterministic behavior
    unsafe {
        extern "C" {
            static mut __bss_start: u8;
            static mut __bss_end: u8;
        }
        let start = core::ptr::addr_of_mut!(__bss_start) as usize;
        let end   = core::ptr::addr_of_mut!(__bss_end) as usize;
        let len = end - start;
        core::ptr::write_bytes(start as *mut u8, 0, len);
    }

    unsafe { uart::init(); }
    unsafe { uart::puts("\n[Noesis-OS] boot...\n"); }

    let (freq_hz, cnt) = unsafe { (timer::cntfrq(), timer::cntvct()) };
    unsafe {
        uart::puts("[Noesis-OS] CNTFRQ_HZ: ");
        uart::put_u64(freq_hz as u64);
        uart::puts(", CNTVCT: ");
        uart::put_u64(cnt);
        uart::puts("\n");
    }

    // Idle loop for now
    loop { unsafe { core::arch::asm!("wfe"); } }
}
