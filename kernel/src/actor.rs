#![allow(dead_code)]

use core::cell::UnsafeCell;

use noesis_common::sched::{Class, Task};

pub type ActorId = u32;
pub type ActorEntry = unsafe extern "C" fn(*mut core::ffi::c_void) -> !;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ActorState {
    Ready,
    Running,
    Waiting,
}

#[derive(Copy, Clone)]
pub struct Actor {
    pub id: ActorId,
    pub class: Class,
    pub deadline_ns: u64,
    pub timeslice_ns: u64,
    pub entry: ActorEntry,
    pub arg: *mut core::ffi::c_void,
    pub state: ActorState,
}

impl Actor {
    pub const fn new(id: ActorId, class: Class, entry: ActorEntry, arg: *mut core::ffi::c_void) -> Self {
        Self {
            id,
            class,
            deadline_ns: 0,
            timeslice_ns: 0,
            entry,
            arg,
            state: ActorState::Ready,
        }
    }

    pub fn with_deadline(mut self, deadline_ns: u64) -> Self {
        self.deadline_ns = deadline_ns;
        self
    }

    pub fn with_timeslice(mut self, timeslice_ns: u64) -> Self {
        self.timeslice_ns = timeslice_ns;
        self
    }

    pub fn to_task(&self) -> Task {
        Task {
            id: self.id,
            class: self.class,
            deadline_ns: self.deadline_ns,
            timeslice_ns: self.timeslice_ns,
            sequence: 0,
        }
    }
}

pub struct ActorTable<const N: usize> {
    actors: UnsafeCell<[Option<Actor>; N]>,
}

unsafe impl<const N: usize> Sync for ActorTable<N> {}

impl<const N: usize> ActorTable<N> {
    pub const fn new() -> Self {
        Self {
            actors: UnsafeCell::new([None; N]),
        }
    }

    pub fn insert(&self, actor: Actor) -> Result<(), Actor> {
        let table = unsafe { &mut *self.actors.get() };
        for slot in table.iter_mut() {
            if slot.is_none() {
                *slot = Some(actor);
                return Ok(());
            }
        }
        Err(actor)
    }

    pub fn iter(&self) -> impl Iterator<Item = Actor> + '_ {
        let table = unsafe { &*self.actors.get() };
        table.iter().copied().filter_map(|a| a)
    }
}
