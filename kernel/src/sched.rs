#![allow(dead_code)]

pub enum Class {
    RealTime,
    BestEffort,
}

pub struct Scheduler;

impl Scheduler {
    pub const fn new() -> Self {
        Scheduler
    }

    pub fn init_rt(&self) {
        // EDF scheduler placeholder.
    }

    pub fn init_be(&self) {
        // RR scheduler placeholder.
    }
}
