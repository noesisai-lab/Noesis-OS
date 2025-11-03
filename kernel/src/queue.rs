#![allow(dead_code)]

pub struct QueueConfig {
    pub slots: usize,
    pub msg_size: usize,
}

pub struct Queue;

impl Queue {
    pub const fn new(_cfg: QueueConfig) -> Self {
        Queue
    }
}
