#![allow(dead_code)]

use core::ptr::NonNull;

use crate::queue;
use crate::region::{self, RegionClass, RegionHandle};
use crate::sched::Scheduler;
use crate::uart;

pub const SYS_REGION_ALLOC: usize = 0;
pub const SYS_REGION_MAP: usize = 1;
pub const SYS_REGION_FREE: usize = 2;
pub const SYS_QUEUE_CREATE: usize = 3;
pub const SYS_ACTOR_SPAWN: usize = 4;
pub const SYS_WAIT: usize = 5;

#[repr(i32)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum SysError {
    InvalidArg = -1,
    NoMemory = -2,
    Unknown = -255,
}

pub type SysResult<T> = Result<T, SysError>;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct RegionOut {
    pub handle: u64,
    pub ptr: u64,
    pub len: u64,
    pub class: u32,
    pub _reserved: u32,
}

pub struct SyscallCtx<'a> {
    pub scheduler: &'a mut Scheduler,
}

impl<'a> SyscallCtx<'a> {
    pub fn new(scheduler: &'a mut Scheduler) -> Self {
        Self { scheduler }
    }
}

pub unsafe fn dispatch(
    ctx: &mut SyscallCtx,
    num: usize,
    arg0: u64,
    arg1: u64,
    arg2: u64,
    arg3: u64,
) -> i64 {
    match num {
        SYS_REGION_ALLOC => region_alloc(arg0, arg1 as u32, arg2).map(|_| 0).unwrap_or_else(|e| e as i64),
        SYS_REGION_MAP => Err(SysError::Unknown).unwrap_or_else(|e| e as i64),
        SYS_REGION_FREE => region_free(arg0).map(|_| 0).unwrap_or_else(|e| e as i64),
        SYS_QUEUE_CREATE => queue_create(arg0, arg1, arg2, arg3).map(|_| 0).unwrap_or_else(|e| e as i64),
        SYS_ACTOR_SPAWN => actor_spawn(ctx, arg0, arg1, arg2).map(|_| 0).unwrap_or_else(|e| e as i64),
        SYS_WAIT => Err(SysError::Unknown).unwrap_or_else(|e| e as i64),
        _ => SysError::InvalidArg as i64,
    }
}

fn region_alloc(bytes: u64, class: u32, out_ptr: u64) -> SysResult<()> {
    if bytes == 0 || out_ptr == 0 {
        return Err(SysError::InvalidArg);
    }

    let class = match class {
        0 => RegionClass::Ddr,
        1 => RegionClass::HugePage,
        2 => RegionClass::HostPinned,
        _ => return Err(SysError::InvalidArg),
    };

    let handle = region::alloc(bytes as usize, class, 64).ok_or(SysError::NoMemory)?;
    unsafe {
        let out = NonNull::new(out_ptr as *mut RegionOut).ok_or(SysError::InvalidArg)?;
        out.as_ptr().write(RegionOut {
            handle: handle.id,
            ptr: handle.ptr as u64,
            len: handle.len as u64,
            class: class as u32,
            _reserved: 0,
        });
    }
    Ok(())
}

fn region_free(handle: u64) -> SysResult<()> {
    if handle == 0 {
        return Err(SysError::InvalidArg);
    }
    // TODO: implement proper handle tracking.
    let _ = handle;
    Ok(())
}

fn queue_create(_slots: u64, _msg_sz: u64, _flags: u64, _out: u64) -> SysResult<()> {
    // Placeholder for future zero-copy queue creation.
    Err(SysError::Unknown)
}

fn actor_spawn(_ctx: &mut SyscallCtx, _entry: u64, _arg: u64, _flags: u64) -> SysResult<()> {
    // Scheduler integration will manage actor lifecycle once userland support exists.
    Err(SysError::Unknown)
}

pub fn init() {
    uart::puts("[Noesis-OS] Syscall interface ready\n");
}
