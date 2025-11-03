# Noesis-OS

Noesis-OS is a tiny ARM64 bare-metal kernel skeleton built for real-time AI inference pipelines and massive parallel compute on Apple Silicon. The design keeps the trusted computing base minimal so we can layer in a six-syscall microkernel, zero-copy queues, and real-time scheduling without legacy baggage.

## macOS Environment Setup (Apple Silicon)

Run these commands on a clean macOS system (Apple Silicon):

```bash
brew update
brew install qemu llvm cmake ninja
```

```bash
/bin/bash -c "$(curl -fsSL https://sh.rustup.rs)" -s -- -y
source $HOME/.cargo/env
rustup default stable
rustup target add aarch64-unknown-none
```

Notes:
- QEMU runs with `-accel hvf` to leverage the Apple Hypervisor Framework.
- We skip UEFI/bootloaders; QEMU loads the binary directly and jumps to `_start` at `0x40000000`.

## Build & Run

```bash
tools/run-qemu.sh
```

## Expected Output

```text
[Noesis-OS] boot...
[Noesis-OS] CNTFRQ_HZ: <number>, CNTVCT: <ticks>
```

## Architecture

- Tiny TCB: a single Rust crate with a handoff from assembly `_start` into `kmain`, zeroing `.bss`, initializing PL011 UART, and sampling architectural timers.
- Predictable latency: no dynamic allocation or scheduler yet; CPU idles with `wfe` ready for deterministic wakeups when timers/interrupts arrive.
- Zero-copy mindset: memory layout and typed regions will remain under explicit control to support future lock-free queues and shared pipeline buffers without copies.

## Roadmap

- Add SPSC ring queue (lock-free) in `kernel/`.
- Add basic EDF (RT) and RR (BE) schedulers.
- Introduce region allocator (bump + slab).
- Add `tools/bench` to report p50/p99 for a synthetic pipeline.
- (Later) Virtio-blk to load a model blob; virtio-net or SLIRP for a UDP gateway.
- (Later) MicroVM image to run on Linux/KVM.
