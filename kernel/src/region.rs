#![allow(dead_code)]

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum RegionClass {
    Ddr,
    HugePage,
    HostPinned,
}

pub struct RegionHandle(u64);

pub fn alloc(_bytes: usize, _class: RegionClass) -> Option<RegionHandle> {
    None
}

pub fn free(_handle: RegionHandle) {}
