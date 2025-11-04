#![allow(dead_code)]
#![allow(static_mut_refs)]

use core::sync::atomic::{AtomicBool, Ordering};

const NET_BASE: usize = 0x1000_2000;
const VIRTIO_MAGIC_VALUE: u32 = 0x74726976;
const VIRTIO_VERSION: u32 = 2;
const VIRTIO_DEVICE_NET: u32 = 1;

const MMIO_MAGIC_VALUE: usize = 0x000;
const MMIO_VERSION: usize = 0x004;
const MMIO_DEVICE_ID: usize = 0x008;
const MMIO_STATUS: usize = 0x070;
const MMIO_QUEUE_SEL: usize = 0x030;
const MMIO_QUEUE_NUM_MAX: usize = 0x034;
const MMIO_QUEUE_NUM: usize = 0x038;
const MMIO_QUEUE_DESC_LOW: usize = 0x080;
const MMIO_QUEUE_DESC_HIGH: usize = 0x084;
const MMIO_QUEUE_AVAIL_LOW: usize = 0x090;
const MMIO_QUEUE_AVAIL_HIGH: usize = 0x094;
const MMIO_QUEUE_USED_LOW: usize = 0x0a0;
const MMIO_QUEUE_USED_HIGH: usize = 0x0a4;
const MMIO_STATUS_ACK: u32 = 1;
const MMIO_STATUS_DRIVER: u32 = 2;
const MMIO_STATUS_FEATURES_OK: u32 = 8;
const MMIO_STATUS_DRIVER_OK: u32 = 4;

const QUEUE_SIZE: usize = 8;

#[repr(C)]
#[derive(Copy, Clone)]
struct VirtqDesc {
    addr: u64,
    len: u32,
    flags: u16,
    next: u16,
}

impl VirtqDesc {
    const fn new() -> Self {
        Self {
            addr: 0,
            len: 0,
            flags: 0,
            next: 0,
        }
    }
}

#[repr(C)]
struct VirtqAvail {
    flags: u16,
    idx: u16,
    ring: [u16; QUEUE_SIZE],
    used_event: u16,
}

impl VirtqAvail {
    const fn new() -> Self {
        Self {
            flags: 0,
            idx: 0,
            ring: [0; QUEUE_SIZE],
            used_event: 0,
        }
    }
}

#[repr(C, align(4096))]
struct VirtqUsed {
    flags: u16,
    idx: u16,
    ring: [(u32, u32); QUEUE_SIZE],
    avail_event: u16,
}

impl VirtqUsed {
    const fn new() -> Self {
        Self {
            flags: 0,
            idx: 0,
            ring: [(0, 0); QUEUE_SIZE],
            avail_event: 0,
        }
    }
}

#[repr(align(16))]
struct Aligned<T>(T);

static mut TX_DESC: Aligned<[VirtqDesc; QUEUE_SIZE]> = Aligned([VirtqDesc::new(); QUEUE_SIZE]);
static mut TX_AVAIL: Aligned<VirtqAvail> = Aligned(VirtqAvail::new());
static mut TX_USED: VirtqUsed = VirtqUsed::new();

static mut RX_DESC: Aligned<[VirtqDesc; QUEUE_SIZE]> = Aligned([VirtqDesc::new(); QUEUE_SIZE]);
static mut RX_AVAIL: Aligned<VirtqAvail> = Aligned(VirtqAvail::new());
static mut RX_USED: VirtqUsed = VirtqUsed::new();

#[repr(u32)]
#[derive(Debug, Copy, Clone)]
pub enum Error {
    NotPresent,
    QueueTooSmall,
}

static INITIALISED: AtomicBool = AtomicBool::new(false);

unsafe fn read32(offset: usize) -> u32 {
    core::ptr::read_volatile((NET_BASE + offset) as *const u32)
}

unsafe fn write32(offset: usize, value: u32) {
    core::ptr::write_volatile((NET_BASE + offset) as *mut u32, value);
}

unsafe fn write64(low: usize, high: usize, value: u64) {
    write32(low, value as u32);
    write32(high, (value >> 32) as u32);
}

pub unsafe fn init() -> Result<(), Error> {
    if read32(MMIO_MAGIC_VALUE) != VIRTIO_MAGIC_VALUE
        || read32(MMIO_VERSION) != VIRTIO_VERSION
        || read32(MMIO_DEVICE_ID) != VIRTIO_DEVICE_NET
    {
        return Err(Error::NotPresent);
    }

    write32(MMIO_STATUS, 0);
    write32(MMIO_STATUS, MMIO_STATUS_ACK);
    write32(MMIO_STATUS, MMIO_STATUS_ACK | MMIO_STATUS_DRIVER);

    setup_queue(0, &mut TX_DESC.0, &mut TX_AVAIL.0, &mut TX_USED)?;
    setup_queue(1, &mut RX_DESC.0, &mut RX_AVAIL.0, &mut RX_USED)?;

    write32(
        MMIO_STATUS,
        MMIO_STATUS_ACK | MMIO_STATUS_DRIVER | MMIO_STATUS_FEATURES_OK,
    );
    write32(
        MMIO_STATUS,
        MMIO_STATUS_ACK | MMIO_STATUS_DRIVER | MMIO_STATUS_FEATURES_OK | MMIO_STATUS_DRIVER_OK,
    );

    INITIALISED.store(true, Ordering::Release);
    crate::uart::puts("[Noesis-OS] virtio-net ready\n");
    Ok(())
}

unsafe fn setup_queue(
    index: u32,
    desc: &mut [VirtqDesc; QUEUE_SIZE],
    avail: &mut VirtqAvail,
    used: &mut VirtqUsed,
) -> Result<(), Error> {
    write32(MMIO_QUEUE_SEL, index);
    let qmax = read32(MMIO_QUEUE_NUM_MAX) as usize;
    if qmax < QUEUE_SIZE {
        return Err(Error::QueueTooSmall);
    }
    write32(MMIO_QUEUE_NUM, QUEUE_SIZE as u32);
    write64(MMIO_QUEUE_DESC_LOW, MMIO_QUEUE_DESC_HIGH, desc.as_ptr() as u64);
    write64(MMIO_QUEUE_AVAIL_LOW, MMIO_QUEUE_AVAIL_HIGH, avail as *mut _ as u64);
    write64(MMIO_QUEUE_USED_LOW, MMIO_QUEUE_USED_HIGH, used as *mut _ as u64);
    Ok(())
}

pub fn is_ready() -> bool {
    INITIALISED.load(Ordering::Acquire)
}
