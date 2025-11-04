#![allow(dead_code)]

use core::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

#[repr(u32)]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum RegionClass {
    Ddr,
    HugePage,
    HostPinned,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct RegionHandle {
    pub id: u64,
    pub ptr: *mut u8,
    pub len: usize,
    pub class: RegionClass,
}

pub struct RegionArena {
    base: *mut u8,
    size: usize,
    cursor: AtomicUsize,
    class: RegionClass,
}

impl RegionArena {
    pub const fn new(base: *mut u8, size: usize, class: RegionClass) -> Self {
        Self {
            base,
            size,
            cursor: AtomicUsize::new(0),
            class,
        }
    }

    pub fn alloc(&self, bytes: usize, align: usize) -> Option<RegionHandle> {
        let align_mask = align - 1;
        let mut offset = self.cursor.load(Ordering::Relaxed);
        loop {
            let aligned = (offset + align_mask) & !align_mask;
            let end = aligned.checked_add(bytes)?;
            if end > self.size {
                return None;
            }
            match self
                .cursor
                .compare_exchange(offset, end, Ordering::AcqRel, Ordering::Acquire)
            {
                Ok(_) => {
                    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
                    let ptr = unsafe { self.base.add(aligned) };
                    return Some(RegionHandle {
                        id,
                        ptr,
                        len: bytes,
                        class: self.class,
                    });
                }
                Err(cur) => offset = cur,
            }
        }
    }
}

static NEXT_ID: AtomicU64 = AtomicU64::new(1);
