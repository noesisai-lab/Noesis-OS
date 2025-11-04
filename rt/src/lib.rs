#![no_std]

#[cfg(test)]
extern crate std;

use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

pub const MAX_STEPS: usize = 8;
pub const MAX_PIPES: usize = 4;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Error {
    InvalidArg,
    RegistryFull,
    ExecutionFailed,
}

pub type Result<T> = core::result::Result<T, Error>;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct JobId(u64);

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct PipeId(u32);

pub struct StepCtx<'a> {
    pub input: &'a [u8],
    pub output: &'a mut [u8],
}

pub type StepFn = fn(&mut StepCtx) -> Result<()>;

#[derive(Clone, Copy)]
pub struct StepDesc {
    pub func: StepFn,
}

#[derive(Clone, Copy)]
pub struct QoSHint {
    pub target_p99_ns: u64,
    pub max_batch: u32,
}

impl QoSHint {
    pub const fn zero() -> Self {
        Self {
            target_p99_ns: 0,
            max_batch: 1,
        }
    }
}

impl Default for QoSHint {
    fn default() -> Self {
        Self::zero()
    }
}

struct Pipeline {
    steps: [StepFn; MAX_STEPS],
    len: usize,
    qos: QoSHint,
}

impl Pipeline {
    const fn new() -> Self {
        Self {
            steps: [noop_step as StepFn; MAX_STEPS],
            len: 0,
            qos: QoSHint::zero(),
        }
    }
}

struct PipelineSlot {
    used: AtomicBool,
    pipeline: UnsafeCell<Pipeline>,
}

unsafe impl Sync for PipelineSlot {}

impl PipelineSlot {
    const fn new() -> Self {
        Self {
            used: AtomicBool::new(false),
            pipeline: UnsafeCell::new(Pipeline::new()),
        }
    }
}

struct Registry {
    slots: [PipelineSlot; MAX_PIPES],
    next_job: AtomicU32,
}

impl Registry {
    const fn new() -> Self {
        const SLOT: PipelineSlot = PipelineSlot::new();
        Self {
            slots: [SLOT; MAX_PIPES],
            next_job: AtomicU32::new(1),
        }
    }

    fn alloc_pipe(&self, steps: &[StepDesc], qos: QoSHint) -> Result<PipeId> {
        if steps.is_empty() || steps.len() > MAX_STEPS {
            return Err(Error::InvalidArg);
        }
        for (idx, slot) in self.slots.iter().enumerate() {
            if slot
                .used
                .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
                .is_ok()
            {
                unsafe {
                    let pipeline = &mut *slot.pipeline.get();
                    pipeline.len = steps.len();
                    pipeline.qos = qos;
                    for (i, step) in steps.iter().enumerate() {
                        pipeline.steps[i] = step.func;
                    }
                }
                return Ok(PipeId(idx as u32));
            }
        }
        Err(Error::RegistryFull)
    }

    fn pipeline(&self, id: PipeId) -> Result<&Pipeline> {
        let idx = id.0 as usize;
        let slot = self.slots.get(idx).ok_or(Error::InvalidArg)?;
        if !slot.used.load(Ordering::Acquire) {
            return Err(Error::InvalidArg);
        }
        unsafe { Ok(&*slot.pipeline.get()) }
    }
}

static REGISTRY: Registry = Registry::new();

pub struct JobDesc {
    pub reserved: u64,
}

pub fn submit(_desc: &JobDesc, _deadline_ns: u64, _stream_id: i32) -> Result<JobId> {
    let id = REGISTRY
        .next_job
        .fetch_add(1, Ordering::Relaxed) as u64;
    Ok(JobId(id))
}

pub fn pipe_create(steps: &[StepDesc], qos: Option<QoSHint>) -> Result<PipeId> {
    let hint = qos.unwrap_or_default();
    REGISTRY.alloc_pipe(steps, hint)
}

pub fn pipe_exec(pipe: PipeId, input: &[u8], output: &mut [u8], _deadline_ns: u64) -> Result<()> {
    let pipeline = REGISTRY.pipeline(pipe)?;
    if input.len() != output.len() {
        return Err(Error::InvalidArg);
    }
    if input.len() > 512 {
        return Err(Error::InvalidArg);
    }
    let mut staging = [0u8; 512];
    let mut current_input = input;

    let len = input.len();
    for i in 0..pipeline.len {
        {
            let staging_slice = &mut staging[..len];
            staging_slice.copy_from_slice(current_input);
            output.copy_from_slice(staging_slice);
            let mut ctx = StepCtx {
                input: staging_slice,
                output,
            };
            let func = pipeline.steps[i];
            func(&mut ctx)?;
        }
        current_input = &output[..];
    }
    Ok(())
}

fn noop_step(_ctx: &mut StepCtx) -> Result<()> {
    Ok(())
}

// Example CPU-oriented step: element-wise saturating add.
pub fn step_add_u8(ctx: &mut StepCtx) -> Result<()> {
    for (dst, src) in ctx.output.iter_mut().zip(ctx.input.iter()) {
        let sum = (*dst as u16) + (*src as u16);
        *dst = sum.min(u8::MAX as u16) as u8;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pipeline_add_executes() {
        let steps = [StepDesc { func: step_add_u8 }];
        let pipe = pipe_create(&steps, None).expect("pipe create");
        let input = [1u8; 8];
        let mut output = [1u8; 8];
        pipe_exec(pipe, &input, &mut output, 0).expect("pipe exec");
        assert_eq!(output, [2u8; 8]);
    }
}
