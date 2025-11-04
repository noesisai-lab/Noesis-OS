#![no_std]

use core::arch::asm;

pub use noesis_common::region::RegionClass;

#[repr(i32)]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Error {
    InvalidArg = -1,
    NoMemory = -2,
    Unknown = -255,
}

pub type Result<T> = core::result::Result<T, Error>;

#[repr(C)]
#[derive(Default, Debug, Copy, Clone)]
pub struct RegionDescriptor {
    pub handle: u64,
    pub ptr: u64,
    pub len: u64,
    pub class: u32,
    pub _reserved: u32,
}

#[inline(always)]
unsafe fn syscall4(num: usize, mut a0: u64, mut a1: u64, mut a2: u64, mut a3: u64) -> i64 {
    let ret: i64;
    asm!(
        "svc 0",
        inlateout("x0") a0 => a0,
        inlateout("x1") a1 => a1,
        inlateout("x2") a2 => a2,
        inlateout("x3") a3 => a3,
        in("x8") num,
        lateout("x4") _,
        lateout("x5") _,
        lateout("x6") _,
        lateout("x7") _,
        options(nostack, preserves_flags)
    );
    ret = a0 as i64;
    ret
}

fn map_err(ret: i64) -> Result<i64> {
    if ret >= 0 {
        Ok(ret)
    } else {
        Err(match ret {
            -1 => Error::InvalidArg,
            -2 => Error::NoMemory,
            _ => Error::Unknown,
        })
    }
}

pub fn region_alloc(bytes: usize, class: RegionClass) -> Result<RegionDescriptor> {
    let mut desc = RegionDescriptor::default();
    let out_ptr = &mut desc as *mut _ as u64;
    unsafe {
        let ret = syscall4(0, bytes as u64, class as u32 as u64, out_ptr, 0);
        map_err(ret)?;
    }
    Ok(desc)
}

pub fn region_free(handle: u64) -> Result<()> {
    unsafe {
        let ret = syscall4(2, handle, 0, 0, 0);
        map_err(ret)?;
    }
    Ok(())
}

pub fn queue_create(slots: usize, msg_sz: usize) -> Result<()> {
    unsafe {
        let ret = syscall4(3, slots as u64, msg_sz as u64, 0, 0);
        map_err(ret).map(|_| ())
    }
}

pub fn actor_spawn(entry: usize, arg: usize) -> Result<()> {
    unsafe {
        let ret = syscall4(4, entry as u64, arg as u64, 0, 0);
        map_err(ret).map(|_| ())
    }
}

pub fn wait(timeout_ns: u64) -> Result<()> {
    unsafe {
        let ret = syscall4(5, timeout_ns, 0, 0, 0);
        map_err(ret).map(|_| ())
    }
}
