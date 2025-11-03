#![no_std]
#![allow(dead_code)]

pub struct JobId(u64);
pub struct PipeId(u64);

pub struct JobDesc;
pub struct PipeDesc;
pub struct IoDesc;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Error {
    NotImplemented,
}

pub type Result<T> = core::result::Result<T, Error>;

pub fn submit(_jd: &JobDesc, _deadline_ns: u64, _stream_id: i32) -> Result<JobId> {
    Err(Error::NotImplemented)
}

pub fn pipe_create(_steps: &[PipeDesc], _qos_hint: Option<u64>) -> Result<PipeId> {
    Err(Error::NotImplemented)
}

pub fn pipe_exec(_pipe: PipeId, _input: &IoDesc, _output: &mut IoDesc, _deadline_ns: u64) -> Result<()> {
    Err(Error::NotImplemented)
}
