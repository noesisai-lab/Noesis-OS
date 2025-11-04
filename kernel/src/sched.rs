#![allow(dead_code)]

use noesis_common::sched::{Class, Scheduler as CoreScheduler, SchedulingDecision};

use crate::actor::Actor;

const RT_CAPACITY: usize = 32;
const BE_CAPACITY: usize = 64;

pub struct Scheduler {
    inner: CoreScheduler<RT_CAPACITY, BE_CAPACITY>,
}

impl Scheduler {
    pub const fn new() -> Self {
        Self {
            inner: CoreScheduler::new(),
        }
    }

    pub fn enqueue(&mut self, actor: &Actor) -> Result<(), ()> {
        let task = actor.to_task();
        match actor.class {
            Class::RealTime => self
                .inner
                .enqueue_rt(task)
                .map_err(|_| ())?,
            Class::BestEffort => self
                .inner
                .enqueue_be(task)
                .map_err(|_| ())?,
        }
        Ok(())
    }

    pub fn next(&mut self) -> Option<SchedulingDecision> {
        self.inner.dequeue()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    pub fn on_complete(&mut self, decision: SchedulingDecision, requeue: bool) {
        if requeue {
            if let Class::BestEffort = decision.task.class {
                let _ = self.inner.requeue_be(decision.task);
            }
        }
    }
}

pub fn boot_selftest() {
    let mut sched = Scheduler::new();

    let actors = [
        Actor::new(1, Class::RealTime, dummy_actor, core::ptr::null_mut())
            .with_deadline(30)
            .with_timeslice(1_000),
        Actor::new(2, Class::RealTime, dummy_actor, core::ptr::null_mut())
            .with_deadline(10)
            .with_timeslice(1_000),
        Actor::new(3, Class::BestEffort, dummy_actor, core::ptr::null_mut())
            .with_timeslice(1_000),
    ];

    for actor in actors.iter() {
        sched.enqueue(actor).ok();
    }

    let mut order = [0u32; 4];
    let mut count = 0;
    while let Some(decision) = sched.next() {
        if count < order.len() {
            order[count] = decision.task.id;
        }
        let requeue = matches!(decision.task.class, Class::BestEffort) && count < 3;
        sched.on_complete(decision, requeue);
        count += 1;
        if count >= 4 {
            break;
        }
    }

    if order == [2, 1, 3, 3] {
        crate::uart::puts("[Noesis-OS] SCHED_SELFTEST PASS\n");
    } else {
        crate::uart::puts("[Noesis-OS] SCHED_SELFTEST FAIL\n");
    }
}

unsafe extern "C" fn dummy_actor(_arg: *mut core::ffi::c_void) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
