#![allow(dead_code)]

use core::mem::MaybeUninit;
use core::sync::atomic::{fence, Ordering};

const VIRTIO_MMIO_BASE: usize = 0x1000_1000;
const VIRTIO_MAGIC_VALUE: usize = 0x74726976;
const VIRTIO_VERSION: usize = 2;
const VIRTIO_DEVICE_BLK: usize = 2;

const MMIO_MAGIC_VALUE: usize = 0x000;
const MMIO_VERSION: usize = 0x004;
const MMIO_DEVICE_ID: usize = 0x008;
const MMIO_VENDOR_ID: usize = 0x00c;
const MMIO_DEVICE_FEATURES: usize = 0x010;
const MMIO_DRIVER_FEATURES: usize = 0x020;
const MMIO_QUEUE_SEL: usize = 0x030;
const MMIO_QUEUE_NUM_MAX: usize = 0x034;
const MMIO_QUEUE_NUM: usize = 0x038;
const MMIO_QUEUE_ALIGN: usize = 0x03c;
const MMIO_QUEUE_PFN: usize = 0x040;
const MMIO_QUEUE_NOTIFY: usize = 0x050;
const MMIO_STATUS: usize = 0x070;
const MMIO_INTERRUPT_STATUS: usize = 0x060;
const MMIO_INTERRUPT_ACK: usize = 0x064;
const MMIO_QUEUE_DESC_LOW: usize = 0x080;
const MMIO_QUEUE_DESC_HIGH: usize = 0x084;
const MMIO_QUEUE_AVAIL_LOW: usize = 0x090;
const MMIO_QUEUE_AVAIL_HIGH: usize = 0x094;
const MMIO_QUEUE_USED_LOW: usize = 0x0a0;
const MMIO_QUEUE_USED_HIGH: usize = 0x0a4;

const VIRTIO_STATUS_ACK: u32 = 1;
const VIRTIO_STATUS_DRIVER: u32 = 2;
const VIRTIO_STATUS_DRIVER_OK: u32 = 4;
const VIRTIO_STATUS_FEATURES_OK: u32 = 8;
const VIRTIO_STATUS_FAILED: u32 = 0x80;

const QUEUE_SIZE: usize = 8;

const VIRTQ_DESC_F_NEXT: u16 = 1;
const VIRTQ_DESC_F_WRITE: u16 = 2;

const VIRTIO_BLK_T_IN: u32 = 0;

#[repr(C)]
#[derive(Clone, Copy)]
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

#[repr(C)]
struct VirtqUsedElem {
    id: u32,
    len: u32,
}

#[repr(C, align(4096))]
struct VirtqUsed {
    flags: u16,
    idx: u16,
    ring: [VirtqUsedElem; QUEUE_SIZE],
    avail_event: u16,
}

impl VirtqUsed {
    const fn new() -> Self {
        const ELEM: VirtqUsedElem = VirtqUsedElem { id: 0, len: 0 };
        Self {
            flags: 0,
            idx: 0,
            ring: [ELEM; QUEUE_SIZE],
            avail_event: 0,
        }
    }
}

#[repr(C, align(16))]
struct BlkRequestHeader {
    typ: u32,
    _reserved: u32,
    sector: u64,
}

#[repr(u32)]
#[derive(Debug, Copy, Clone)]
pub enum Error {
    NotPresent,
    QueueTooSmall,
    DeviceError,
}

#[repr(align(16))]
struct Aligned<T>(T);

static mut DESC_RING: Aligned<[VirtqDesc; QUEUE_SIZE]> = Aligned([VirtqDesc::new(); QUEUE_SIZE]);
static mut AVAIL_RING: Aligned<VirtqAvail> = Aligned(VirtqAvail::new());
static mut USED_RING: VirtqUsed = VirtqUsed::new();
static mut REQUEST_HDR: Aligned<BlkRequestHeader> = Aligned(BlkRequestHeader {
    typ: 0,
    _reserved: 0,
    sector: 0,
});
static mut STATUS_BYTE: Aligned<[u8; QUEUE_SIZE]> = Aligned([0; QUEUE_SIZE]);

static mut INITIALISED: bool = false;

#[inline(always)]
unsafe fn mmio_read(addr: usize) -> u32 {
    core::ptr::read_volatile((VIRTIO_MMIO_BASE + addr) as *const u32)
}

#[inline(always)]
unsafe fn mmio_write(addr: usize, value: u32) {
    core::ptr::write_volatile((VIRTIO_MMIO_BASE + addr) as *mut u32, value);
}

#[inline(always)]
unsafe fn mmio_write64(low: usize, high: usize, value: u64) {
    mmio_write(low, value as u32);
    mmio_write(high, (value >> 32) as u32);
}

pub unsafe fn init() -> Result<(), Error> {
    if mmio_read(MMIO_MAGIC_VALUE) as usize != VIRTIO_MAGIC_VALUE {
        return Err(Error::NotPresent);
    }
    if mmio_read(MMIO_VERSION) as usize != VIRTIO_VERSION {
        return Err(Error::NotPresent);
    }
    if mmio_read(MMIO_DEVICE_ID) as usize != VIRTIO_DEVICE_BLK {
        return Err(Error::NotPresent);
    }

    mmio_write(MMIO_STATUS, 0);
    mmio_write(MMIO_STATUS, VIRTIO_STATUS_ACK);
    mmio_write(MMIO_STATUS, VIRTIO_STATUS_ACK | VIRTIO_STATUS_DRIVER);

    mmio_write(MMIO_QUEUE_SEL, 0);
    let queue_max = mmio_read(MMIO_QUEUE_NUM_MAX) as usize;
    if queue_max == 0 || queue_max < QUEUE_SIZE {
        return Err(Error::QueueTooSmall);
    }
    mmio_write(MMIO_QUEUE_NUM, QUEUE_SIZE as u32);
    mmio_write64(MMIO_QUEUE_DESC_LOW, MMIO_QUEUE_DESC_HIGH, &DESC_RING.0 as *const _ as u64);
    mmio_write64(MMIO_QUEUE_AVAIL_LOW, MMIO_QUEUE_AVAIL_HIGH, &AVAIL_RING.0 as *const _ as u64);
    mmio_write64(MMIO_QUEUE_USED_LOW, MMIO_QUEUE_USED_HIGH, &USED_RING as *const _ as u64);

    mmio_write(MMIO_STATUS, VIRTIO_STATUS_ACK | VIRTIO_STATUS_DRIVER | VIRTIO_STATUS_FEATURES_OK);
    mmio_write(MMIO_STATUS, VIRTIO_STATUS_ACK | VIRTIO_STATUS_DRIVER | VIRTIO_STATUS_FEATURES_OK | VIRTIO_STATUS_DRIVER_OK);

    INITIALISED = true;
    crate::uart::puts("[Noesis-OS] virtio-blk online\n");
    Ok(())
}

pub unsafe fn read_block(lba: u64, buffer: &mut [u8]) -> Result<(), Error> {
    if !INITIALISED {
        return Err(Error::NotPresent);
    }
    if buffer.is_empty() {
        return Err(Error::DeviceError);
    }

    let desc = &mut DESC_RING.0;
    let avail = &mut AVAIL_RING.0;
    let used = &mut USED_RING;

    desc[0].addr = &REQUEST_HDR.0 as *const _ as u64;
    desc[0].len = core::mem::size_of::<BlkRequestHeader>() as u32;
    desc[0].flags = VIRTQ_DESC_F_NEXT;
    desc[0].next = 1;

    REQUEST_HDR.0.typ = VIRTIO_BLK_T_IN;
    REQUEST_HDR.0._reserved = 0;
    REQUEST_HDR.0.sector = lba;

    desc[1].addr = buffer.as_ptr() as u64;
    desc[1].len = buffer.len() as u32;
    desc[1].flags = VIRTQ_DESC_F_NEXT | VIRTQ_DESC_F_WRITE;
    desc[1].next = 2;

    STATUS_BYTE.0[0] = 0;
    desc[2].addr = STATUS_BYTE.0.as_ptr() as u64;
    desc[2].len = 1;
    desc[2].flags = VIRTQ_DESC_F_WRITE;
    desc[2].next = 0;

    fence(Ordering::SeqCst);
    avail.ring[(avail.idx as usize) % QUEUE_SIZE] = 0;
    avail.idx = avail.idx.wrapping_add(1);
    mmio_write(MMIO_QUEUE_NOTIFY, 0);

    while used.idx == 0 {
        core::hint::spin_loop();
    }

    fence(Ordering::SeqCst);
    let isr = mmio_read(MMIO_INTERRUPT_STATUS);
    if isr != 0 {
        mmio_write(MMIO_INTERRUPT_ACK, isr);
    }
    if STATUS_BYTE.0[0] != 0 {
        return Err(Error::DeviceError);
    }

    // Clear used ring for next request
    used.idx = 0;
    Ok(())
}
