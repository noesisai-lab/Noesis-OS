#![allow(dead_code)]

use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

const TRACE_CAP: usize = 256;

#[repr(u16)]
#[derive(Copy, Clone)]
pub enum TraceKind {
    QueueEnqueue = 1,
    QueueDequeue = 2,
    RegionAlloc = 3,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct TraceEntry {
    pub ts: u64,
    pub kind: u16,
    pub flags: u16,
    pub arg0: u32,
    pub arg1: u32,
}

impl Default for TraceEntry {
    fn default() -> Self {
        Self {
            ts: 0,
            kind: 0,
            flags: 0,
            arg0: 0,
            arg1: 0,
        }
    }
}

struct TraceBuffer {
    enabled: AtomicBool,
    head: AtomicUsize,
    entries: UnsafeCell<[TraceEntry; TRACE_CAP]>,
}

unsafe impl Sync for TraceBuffer {}

impl TraceBuffer {
    const fn new() -> Self {
        Self {
            enabled: AtomicBool::new(false),
            head: AtomicUsize::new(0),
            entries: UnsafeCell::new([TraceEntry {
                ts: 0,
                kind: 0,
                flags: 0,
                arg0: 0,
                arg1: 0,
            }; TRACE_CAP]),
        }
    }

    fn push(&self, entry: TraceEntry) {
        if !self.enabled.load(Ordering::Relaxed) {
            return;
        }
        let idx = self.head.fetch_add(1, Ordering::Relaxed) % TRACE_CAP;
        unsafe {
            (*self.entries.get())[idx] = entry;
        }
    }

    pub fn snapshot(&self) -> ([TraceEntry; TRACE_CAP], usize) {
        let mut out = [TraceEntry::default(); TRACE_CAP];
        let head = self.head.load(Ordering::Acquire);
        unsafe {
            out.copy_from_slice(&*self.entries.get());
        }
        (out, head)
    }
}

static TRACE: TraceBuffer = TraceBuffer::new();
static QUEUE_ENQ: AtomicU64 = AtomicU64::new(0);
static QUEUE_DEQ: AtomicU64 = AtomicU64::new(0);
static REGION_ALLOC: AtomicU64 = AtomicU64::new(0);

#[derive(Default, Debug, Copy, Clone)]
pub struct Counters {
    pub queue_enqueued: u64,
    pub queue_dequeued: u64,
    pub region_allocs: u64,
}

pub fn enable_trace(enable: bool) {
    TRACE.enabled.store(enable, Ordering::Release);
}

pub fn counters() -> Counters {
    Counters {
        queue_enqueued: QUEUE_ENQ.load(Ordering::Relaxed),
        queue_dequeued: QUEUE_DEQ.load(Ordering::Relaxed),
        region_allocs: REGION_ALLOC.load(Ordering::Relaxed),
    }
}

pub fn record(kind: TraceKind, arg0: u32, arg1: u32) {
    let entry = TraceEntry {
        ts: crate::timer::now_ns(),
        kind: kind as u16,
        flags: 0,
        arg0,
        arg1,
    };
    TRACE.push(entry);
}

pub fn inc_queue_enq() {
    QUEUE_ENQ.fetch_add(1, Ordering::Relaxed);
    record(TraceKind::QueueEnqueue, 0, 0);
}

pub fn inc_queue_deq() {
    QUEUE_DEQ.fetch_add(1, Ordering::Relaxed);
    record(TraceKind::QueueDequeue, 0, 0);
}

pub fn inc_region_alloc(bytes: usize) {
    REGION_ALLOC.fetch_add(1, Ordering::Relaxed);
    record(TraceKind::RegionAlloc, bytes as u32, 0);
}

pub fn dump_to_uart() {
    let (entries, head) = TRACE.snapshot();
    crate::uart::puts("[Noesis-OS] Trace head: ");
    crate::uart::put_u64(head as u64);
    crate::uart::puts("\n");
    for entry in entries.iter().take(TRACE_CAP.min(4)) {
        if entry.ts == 0 {
            continue;
        }
        crate::uart::puts("[Trace] kind=");
        crate::uart::put_u64(entry.kind as u64);
        crate::uart::puts(" ts=");
        crate::uart::put_u64(entry.ts);
        crate::uart::puts(" arg0=");
        crate::uart::put_u64(entry.arg0 as u64);
        crate::uart::puts("\n");
    }
}
