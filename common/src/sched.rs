#![allow(dead_code)]

use core::cmp::Ordering;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Class {
    RealTime,
    BestEffort,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: u32,
    pub class: Class,
    pub deadline_ns: u64,
    pub timeslice_ns: u64,
    pub sequence: u64,
}

impl Default for Task {
    fn default() -> Self {
        Self {
            id: 0,
            class: Class::BestEffort,
            deadline_ns: 0,
            timeslice_ns: 0,
            sequence: 0,
        }
    }
}

impl Task {
    #[inline(always)]
    fn rt_cmp(&self, other: &Self) -> Ordering {
        match self.deadline_ns.cmp(&other.deadline_ns) {
            Ordering::Equal => self.sequence.cmp(&other.sequence),
            ord => ord,
        }
    }
}

pub struct EdfQueue<const N: usize> {
    heap: [Task; N],
    len: usize,
}

impl<const N: usize> EdfQueue<N> {
    pub const fn new() -> Self {
        Self {
            heap: [Task {
                id: 0,
                class: Class::RealTime,
                deadline_ns: u64::MAX,
                timeslice_ns: 0,
                sequence: 0,
            }; N],
            len: 0,
        }
    }

    #[inline(always)]
    pub fn len(&self) -> usize {
        self.len
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn push(&mut self, task: Task) -> Result<(), Task> {
        if self.len == N {
            return Err(task);
        }
        let mut idx = self.len;
        self.len += 1;
        while idx > 0 {
            let parent = (idx - 1) / 2;
            if self.heap[parent].rt_cmp(&task) != Ordering::Greater {
                break;
            }
            self.heap[idx] = self.heap[parent];
            idx = parent;
        }
        self.heap[idx] = task;
        Ok(())
    }

    pub fn pop_min(&mut self) -> Option<Task> {
        if self.len == 0 {
            return None;
        }
        let root = self.heap[0];
        self.len -= 1;
        if self.len == 0 {
            return Some(root);
        }
        let last = self.heap[self.len];
        self.heap[0] = last;
        self.sift_down(0);
        Some(root)
    }

    fn sift_down(&mut self, mut idx: usize) {
        let len = self.len;
        let mut child = idx * 2 + 1;
        let item = self.heap[idx];
        while child < len {
            let right = child + 1;
            let mut smallest = child;
            if right < len && self.heap[right].rt_cmp(&self.heap[child]) == Ordering::Less {
                smallest = right;
            }
            if self.heap[smallest].rt_cmp(&item) != Ordering::Less {
                break;
            }
            self.heap[idx] = self.heap[smallest];
            idx = smallest;
            child = idx * 2 + 1;
        }
        self.heap[idx] = item;
    }
}

pub struct RrQueue<const N: usize> {
    buffer: [Option<Task>; N],
    head: usize,
    tail: usize,
    len: usize,
}

impl<const N: usize> RrQueue<N> {
    pub const fn new() -> Self {
        Self {
            buffer: [None; N],
            head: 0,
            tail: 0,
            len: 0,
        }
    }

    #[inline(always)]
    pub fn len(&self) -> usize {
        self.len
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn push(&mut self, task: Task) -> Result<(), Task> {
        if self.len == N {
            return Err(task);
        }
        self.buffer[self.tail] = Some(task);
        self.tail = (self.tail + 1) % N;
        self.len += 1;
        Ok(())
    }

    pub fn pop(&mut self) -> Option<Task> {
        if self.len == 0 {
            return None;
        }
        let slot = &mut self.buffer[self.head];
        let task = slot.take();
        self.head = (self.head + 1) % N;
        self.len -= 1;
        task
    }

    pub fn pop_and_rotate(&mut self) -> Option<Task> {
        let task = self.pop()?;
        self.push(task).ok()?;
        Some(task)
    }
}

#[derive(Debug, Copy, Clone)]
pub struct SchedulingDecision {
    pub task: Task,
}

pub struct Scheduler<const RT_CAP: usize, const BE_CAP: usize> {
    rt: EdfQueue<RT_CAP>,
    be: RrQueue<BE_CAP>,
    seq: u64,
}

impl<const RT_CAP: usize, const BE_CAP: usize> Scheduler<RT_CAP, BE_CAP> {
    pub const fn new() -> Self {
        Self {
            rt: EdfQueue::new(),
            be: RrQueue::new(),
            seq: 0,
        }
    }

    fn next_sequence(&mut self) -> u64 {
        let seq = self.seq;
        self.seq = self.seq.wrapping_add(1);
        seq
    }

    pub fn enqueue_rt(&mut self, mut task: Task) -> Result<(), Task> {
        task.class = Class::RealTime;
        task.sequence = self.next_sequence();
        self.rt.push(task)
    }

    pub fn enqueue_be(&mut self, mut task: Task) -> Result<(), Task> {
        task.class = Class::BestEffort;
        task.sequence = self.next_sequence();
        self.be.push(task)
    }

    pub fn dequeue(&mut self) -> Option<SchedulingDecision> {
        if let Some(task) = self.rt.pop_min() {
            return Some(SchedulingDecision { task });
        }
        self.be.pop().map(|task| SchedulingDecision { task })
    }

    pub fn is_empty(&self) -> bool {
        self.rt.is_empty() && self.be.is_empty()
    }

    pub fn requeue_be(&mut self, task: Task) -> Result<(), Task> {
        self.be.push(task)
    }
}
