#![no_std]
#![no_main]

use core::panic::PanicInfo;

use core::arch::global_asm;

global_asm!(include_str!("../start.S"));

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    noesis_kernel::panic_handler()
}

#[no_mangle]
extern "C" fn kmain() -> ! {
    noesis_kernel::kernel_entry()
}
