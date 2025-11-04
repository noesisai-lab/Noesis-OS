#![allow(dead_code)]

use core::cell::UnsafeCell;
use core::marker::PhantomData;
use core::sync::atomic::{AtomicUsize, Ordering};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum QueueError {
    Full,
    Empty,
}

#[repr(align(64))]
pub struct QueueStorage<const BYTES: usize> {
    buf: UnsafeCell<[u8; BYTES]>,
}

unsafe impl<const BYTES: usize> Sync for QueueStorage<BYTES> {}
unsafe impl<const BYTES: usize> Send for QueueStorage<BYTES> {}

impl<const BYTES: usize> QueueStorage<BYTES> {
    pub const fn new() -> Self {
        Self {
            buf: UnsafeCell::new([0; BYTES]),
        }
    }

    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut u8 {
        self.buf.get() as *mut u8
    }
}

pub struct SpscQueue<'a> {
    capacity: usize,
    msg_size: usize,
    head: AtomicUsize,
    tail: AtomicUsize,
    buffer: *mut u8,
    _marker: PhantomData<&'a mut [u8]>,
}

unsafe impl<'a> Send for SpscQueue<'a> {}
unsafe impl<'a> Sync for SpscQueue<'a> {}

pub struct Producer<'a> {
    queue: &'a SpscQueue<'a>,
}

pub struct Consumer<'a> {
    queue: &'a SpscQueue<'a>,
}

impl<'a> SpscQueue<'a> {
    pub const fn from_parts(buffer: *mut u8, capacity: usize, msg_size: usize) -> Self {
        Self {
            capacity,
            msg_size,
            head: AtomicUsize::new(0),
            tail: AtomicUsize::new(0),
            buffer,
            _marker: PhantomData,
        }
    }

    pub const fn from_storage<const BYTES: usize>(storage: &'a QueueStorage<BYTES>, capacity: usize, msg_size: usize) -> Self {
        Self::from_parts(storage.as_ptr(), capacity, msg_size)
    }

    pub fn split(&'a self) -> (Producer<'a>, Consumer<'a>) {
        (Producer { queue: self }, Consumer { queue: self })
    }

    #[inline(always)]
    fn index(&self, ticket: usize) -> usize {
        ticket % self.capacity
    }

    #[inline(always)]
    fn slot_ptr(&self, idx: usize) -> *mut u8 {
        unsafe { self.buffer.add(idx * self.msg_size) }
    }

    fn len_internal(&self) -> usize {
        let tail = self.tail.load(Ordering::Acquire);
        let head = self.head.load(Ordering::Acquire);
        tail.wrapping_sub(head)
    }

    pub fn len(&self) -> usize {
        self.len_internal().min(self.capacity)
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn is_full(&self) -> bool {
        self.len_internal() >= self.capacity
    }

    pub fn is_empty(&self) -> bool {
        self.len_internal() == 0
    }
}

impl<'a> Producer<'a> {
    pub fn try_enqueue<F>(&self, fill: F) -> Result<(), QueueError>
    where
        F: FnOnce(&mut [u8]),
    {
        let tail = self.queue.tail.load(Ordering::Relaxed);
        let head = self.queue.head.load(Ordering::Acquire);
        if tail.wrapping_sub(head) >= self.queue.capacity {
            return Err(QueueError::Full);
        }
        let idx = self.queue.index(tail);
        let ptr = self.queue.slot_ptr(idx);
        unsafe {
            let slice = core::slice::from_raw_parts_mut(ptr, self.queue.msg_size);
            fill(slice);
        }
        self.queue
            .tail
            .store(tail.wrapping_add(1), Ordering::Release);
        Ok(())
    }
}

impl<'a> Consumer<'a> {
    pub fn try_dequeue<F>(&self, consume: F) -> Result<(), QueueError>
    where
        F: FnOnce(&[u8]),
    {
        let head = self.queue.head.load(Ordering::Relaxed);
        let tail = self.queue.tail.load(Ordering::Acquire);
        if head == tail {
            return Err(QueueError::Empty);
        }
        let idx = self.queue.index(head);
        let ptr = self.queue.slot_ptr(idx);
        let slice = unsafe { core::slice::from_raw_parts(ptr, self.queue.msg_size) };
        consume(slice);
        self.queue
            .head
            .store(head.wrapping_add(1), Ordering::Release);
        Ok(())
    }
}

pub struct SpmcQueue<'a> {
    capacity: usize,
    msg_size: usize,
    head: AtomicUsize,
    tail: AtomicUsize,
    buffer: *mut u8,
    _marker: PhantomData<&'a mut [u8]>,
}

unsafe impl<'a> Send for SpmcQueue<'a> {}
unsafe impl<'a> Sync for SpmcQueue<'a> {}

pub struct SpmcProducer<'a> {
    queue: &'a SpmcQueue<'a>,
}

pub struct SpmcConsumer<'a> {
    queue: &'a SpmcQueue<'a>,
}

impl<'a> SpmcQueue<'a> {
    pub const fn from_parts(buffer: *mut u8, capacity: usize, msg_size: usize) -> Self {
        Self {
            capacity,
            msg_size,
            head: AtomicUsize::new(0),
            tail: AtomicUsize::new(0),
            buffer,
            _marker: PhantomData,
        }
    }

    pub const fn from_storage<const BYTES: usize>(storage: &'a QueueStorage<BYTES>, capacity: usize, msg_size: usize) -> Self {
        Self::from_parts(storage.as_ptr(), capacity, msg_size)
    }

    pub fn split(&'a self) -> (SpmcProducer<'a>, SpmcConsumer<'a>) {
        (SpmcProducer { queue: self }, SpmcConsumer { queue: self })
    }

    #[inline(always)]
    fn index(&self, ticket: usize) -> usize {
        ticket % self.capacity
    }

    #[inline(always)]
    fn slot_ptr(&self, idx: usize) -> *mut u8 {
        unsafe { self.buffer.add(idx * self.msg_size) }
    }

    fn len_internal(&self) -> usize {
        let tail = self.tail.load(Ordering::Acquire);
        let head = self.head.load(Ordering::Acquire);
        tail.wrapping_sub(head)
    }

    pub fn len(&self) -> usize {
        self.len_internal().min(self.capacity)
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }
}

impl<'a> SpmcProducer<'a> {
    pub fn try_enqueue<F>(&self, fill: F) -> Result<(), QueueError>
    where
        F: FnOnce(&mut [u8]),
    {
        let tail = self.queue.tail.load(Ordering::Relaxed);
        let head = self.queue.head.load(Ordering::Acquire);
        if tail.wrapping_sub(head) >= self.queue.capacity {
            return Err(QueueError::Full);
        }
        let idx = self.queue.index(tail);
        let ptr = self.queue.slot_ptr(idx);
        unsafe {
            let slice = core::slice::from_raw_parts_mut(ptr, self.queue.msg_size);
            fill(slice);
        }
        self.queue
            .tail
            .store(tail.wrapping_add(1), Ordering::Release);
        Ok(())
    }
}

impl<'a> SpmcConsumer<'a> {
    pub fn try_dequeue<F>(&self, consume: F) -> Result<(), QueueError>
    where
        F: FnOnce(&[u8]),
    {
        loop {
            let head = self.queue.head.load(Ordering::Acquire);
            let tail = self.queue.tail.load(Ordering::Acquire);
            if head == tail {
                return Err(QueueError::Empty);
            }
            if self
                .queue
                .head
                .compare_exchange(head, head.wrapping_add(1), Ordering::AcqRel, Ordering::Acquire)
                .is_ok()
            {
                let idx = self.queue.index(head);
                let ptr = self.queue.slot_ptr(idx);
                let slice = unsafe { core::slice::from_raw_parts(ptr, self.queue.msg_size) };
                consume(slice);
                return Ok(());
            }
        }
    }
}
