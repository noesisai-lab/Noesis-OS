# Noesis-OS

Noesis-OS is a bare-metal ARM64 microkernel designed for on-device AI inference and heavily parallel compute on edge boards and microVMs. The Rust `no_std` codebase keeps the trusted computing base tiny, favors zero-copy messaging, and provides low-latency telemetry so workloads can access hardware with minimal overhead.

## Highlights

- **Instant boot on QEMU/HVF** – bespoke linker script, `start.S` bootstrap, static stack.
- **Timer & telemetry** – reads CNTFRQ/CNTVCT, exposes `now_ns()/sleep_until()`, ships with a trace ring buffer and atomic counters.
- **Lock-free IPC** – SPSC & SPMC queues retain ownership semantics, paving the way for full zero-copy pipelines.
- **Hybrid scheduler** – EDF for real-time actors, RR for best-effort tasks, with API hooks for lifecycle expansion.
- **Runtime pipelines** – up to 8-step pipelines, CPU step primitives (e.g. `step_add_u8`), and dedicated tests in `rt/`.
- **Virtio drivers** – blk/net scaffolding (queue setup, DMA descriptors) to ingest model blobs and network traffic.
- **MicroVM packaging** – scripts to assemble raw images and launch the kernel under KVM on Linux hosts.

## Quick start (macOS Apple Silicon)

```bash
brew update && brew install qemu llvm cmake ninja
/bin/bash -c "$(curl -fsSL https://sh.rustup.rs)" -s -- -y
source "$HOME/.cargo/env"
rustup default stable
rustup target add aarch64-unknown-none
```

## Build, test, smoke

Host-side tests (unit/property):

```bash
cargo test -p noesis-host-tests
cargo test -p noesis-rt
```

HVF smoke (UART banner + queue/region self-tests):

```bash
./tools/smoke.py --timeout 20
```

Expected output:

```text
[Noesis-OS] boot...
[Noesis-OS] CNTFRQ_HZ: <freq>, CNTVCT: <ticks>
[Noesis-OS] BOOT_DELTA: <nanoseconds>
[Noesis-OS] QUEUE_SELFTEST PASS
```

MicroVM packaging (outputs in `dist/`):

```bash
./tools/build-microvm.sh
```

Run on a Linux/KVM host (requires privileges):

```bash
./tools/run-kvm.sh
```

## Repository layout

```
noesis-os/
├── kernel/          # microkernel Rust + assembly bootstrap
│   ├── arch/        # AArch64 helpers
│   ├── blk_virtio.rs / net_virtio.rs
│   ├── sched.rs / actor.rs / syscall.rs
│   └── trace.rs     # telemetry & tracing
├── common/          # shared crates (queues, regions, scheduler)
├── rt/              # runtime jobs/pipelines (no_std)
├── apps/infer-daemon# userland shim (svc 0)
├── host-tests/      # std tests (queues, regions, scheduler)
└── tools/           # scripts for build/run/smoke/packaging
```

## Tooling

- `tools/run-qemu.sh` / `tools/run-qemu-debug.sh` – fast boot with HVF / GDB stub.
- `tools/smoke.py` – builds + launches QEMU, asserts UART banner.
- `tools/mkimg.sh` – creates raw images and embeds payloads (e.g. a model blob).
- `tools/send-udp.py` – virtio-net UDP harness.
- `tools/build-microvm.sh` & `tools/run-kvm.sh` – packaging pipeline and runner for Linux/KVM.
- `tools/uart-expect.py` – UART stream parser, handy in CI.

## Milestones at a glance

| ID  | Scope | Status |
|-----|-------|:-----:|
| M0  | Workspace + HVF harness | ✅ |
| M1  | Timer API (`now_ns`, `sleep_for_ms`), tickless idle | ✅ |
| M2  | SPSC/SPMC queues + typed regions + self-tests | ✅ |
| M3  | EDF/RR scheduler & actor stubs | ✅ |
| M4  | 6-syscall ABI + user-mode shim | ✅ |
| M5  | Runtime pipeline registry + CPU step | ✅ |
| M6  | Virtio-blk setup + image tooling | ✅ |
| M7  | Virtio-net queue provisioning + UDP harness | ✅ |
| M8  | Telemetry counters + trace ring | ✅ |
| M9  | MicroVM packaging for KVM | ✅ |

## Troubleshooting

- `qemu-system-aarch64: command not found` → ensure Homebrew QEMU is in `PATH`.
- `HVF does not support providing Virtualization extensions` → reinstall QEMU (flag removed already).
- Interactive debugging → `./tools/run-qemu-debug.sh` pauses QEMU and exposes GDB on `tcp::1234`.
- For UDP tests, make sure `hostfwd=udp::5555-:5555` is free on the host.

## License

Released under the [MIT License](./LICENSE).
