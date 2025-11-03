#![allow(dead_code)]

// QEMU "virt" PL011 UART base MMIO
const PL011_BASE: usize = 0x0900_0000;
const DR: usize  = 0x00;
const FR: usize  = 0x18;
const TXFF: u32  = 1 << 5;

#[inline(always)]
unsafe fn mmio32(off: usize) -> *mut u32 {
    (PL011_BASE + off) as *mut u32
}

pub fn init() {
    // QEMU defaults are ready-to-use; keep hook for future configuration.
}

pub fn putc(c: u8) {
    unsafe {
        while core::ptr::read_volatile(mmio32(FR)) & TXFF != 0 {}
        core::ptr::write_volatile(mmio32(DR), c as u32);
    }
}

pub fn puts(s: &str) {
    for b in s.bytes() {
        if b == b'\n' { putc(b'\r'); }
        putc(b);
    }
}

pub fn put_u64(mut v: u64) {
    // Minimal decimal print
    let mut buf = [0u8; 20];
    let mut i = 0;
    if v == 0 {
        putc(b'0'); return;
    }
    while v > 0 {
        let d = (v % 10) as u8;
        buf[i] = b'0' + d;
        i += 1;
        v /= 10;
    }
    while i > 0 {
        i -= 1;
        putc(buf[i]);
    }
}
