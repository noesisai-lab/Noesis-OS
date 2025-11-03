#![allow(dead_code)]

pub const SYS_REGION_ALLOC: usize = 0;
pub const SYS_REGION_MAP: usize = 1;
pub const SYS_REGION_FREE: usize = 2;
pub const SYS_QUEUE_CREATE: usize = 3;
pub const SYS_ACTOR_SPAWN: usize = 4;
pub const SYS_WAIT: usize = 5;

pub type SysResult<T> = Result<T, SysError>;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum SysError {
    InvalidArg,
    NoMemory,
    Unknown,
}
