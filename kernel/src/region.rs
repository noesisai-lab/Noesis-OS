#![allow(static_mut_refs)]

use core::sync::atomic::{AtomicBool, Ordering};

use noesis_common::region::{RegionArena, RegionClass, RegionHandle};
use crate::trace;
use crate::uart;

const DDR_BYTES: usize = 1 * 1024 * 1024; // 1 MiB
const HUGE_BYTES: usize = 512 * 1024; // 512 KiB
const HOST_PINNED_BYTES: usize = 512 * 1024; // Stub placeholder

#[repr(align(64))]
struct Aligned<const N: usize> {
    buf: [u8; N],
}

static mut DDR_MEM: Aligned<DDR_BYTES> = Aligned { buf: [0; DDR_BYTES] };
static mut HUGE_MEM: Aligned<HUGE_BYTES> = Aligned { buf: [0; HUGE_BYTES] };
static mut HOST_PINNED_MEM: Aligned<HOST_PINNED_BYTES> = Aligned { buf: [0; HOST_PINNED_BYTES] };

static INIT: AtomicBool = AtomicBool::new(false);
static mut DDR_ARENA: Option<RegionArena> = None;
static mut HUGE_ARENA: Option<RegionArena> = None;
static mut HOST_PINNED_ARENA: Option<RegionArena> = None;

fn init_once() {
    if INIT.load(Ordering::Acquire) {
        return;
    }
    unsafe {
        let ddr_base = core::ptr::addr_of_mut!(DDR_MEM.buf) as *mut [u8; DDR_BYTES];
        let huge_base = core::ptr::addr_of_mut!(HUGE_MEM.buf) as *mut [u8; HUGE_BYTES];
        let pinned_base = core::ptr::addr_of_mut!(HOST_PINNED_MEM.buf) as *mut [u8; HOST_PINNED_BYTES];

        DDR_ARENA = Some(RegionArena::new((*ddr_base).as_mut_ptr(), DDR_BYTES, RegionClass::Ddr));
        HUGE_ARENA = Some(RegionArena::new((*huge_base).as_mut_ptr(), HUGE_BYTES, RegionClass::HugePage));
        HOST_PINNED_ARENA = Some(RegionArena::new(
            (*pinned_base).as_mut_ptr(),
            HOST_PINNED_BYTES,
            RegionClass::HostPinned,
        ));
    }
    INIT.store(true, Ordering::Release);
}

fn arena_for(class: RegionClass) -> &'static RegionArena {
    init_once();
    unsafe {
        match class {
            RegionClass::Ddr => DDR_ARENA.as_ref().unwrap(),
            RegionClass::HugePage => HUGE_ARENA.as_ref().unwrap(),
            RegionClass::HostPinned => HOST_PINNED_ARENA.as_ref().unwrap(),
        }
    }
}

pub fn alloc(bytes: usize, class: RegionClass, align: usize) -> Option<RegionHandle> {
    let handle = arena_for(class).alloc(bytes, align.max(64))?;
    trace::inc_region_alloc(bytes);
    Some(handle)
}

pub fn free(_handle: RegionHandle) {
    // TODO: add freelist bookkeeping once reclamation is needed.
}

pub fn boot_selftest() -> bool {
    match alloc(4096, RegionClass::Ddr, 64) {
        Some(handle) => {
            uart::puts("[Noesis-OS] REGION_SELFTEST ptr=0x");
            uart::put_u64(handle.ptr as u64);
            uart::puts(", len=");
            uart::put_u64(handle.len as u64);
            uart::puts(" -> PASS\n");
            true
        }
        None => {
            uart::puts("[Noesis-OS] REGION_SELFTEST FAIL\n");
            false
        }
    }
}
