# Noesis-OS

Noesis-OS is a minimal ARM64 bare-metal microkernel designed to deliver real-time AI inference and massive parallel compute on modern Apple Silicon hosts. The system keeps the trusted computing base lean while paving the way for six microkernel syscalls, zero-copy messaging, typed regions, mixed RT/BE scheduling, and a tiny pipeline runtime.

## Host Environment (macOS Apple Silicon)

```bash
brew update
brew install qemu llvm cmake ninja
```

```bash
/bin/bash -c "$(curl -fsSL https://sh.rustup.rs)" -s -- -y
source "$HOME/.cargo/env"
rustup default stable
rustup target add aarch64-unknown-none
```

Notes:
- QEMU uses the Hypervisor Framework via `-accel hvf` for near-native boot speed.
- The kernel is loaded directly (no UEFI/bootloader). QEMU jumps to `_start` at `0x4000_0000`.

## Build & Smoke Test (M0)

```bash
./tools/run-qemu.sh | python3 ./tools/uart-expect.py --expect "[Noesis-OS] BOOT_DELTA"
```

Expected UART banner:

```text
[Noesis-OS] boot...
[Noesis-OS] CNTFRQ_HZ: <freq>, CNTVCT: <ticks>
[Noesis-OS] BOOT_DELTA: <nanoseconds>
```

The helper prints a PASS/FAIL line and exits non-zero on failure, making it suitable for CI.

## Repository Layout

```
noesis-os/
├── .cargo/                # Cross-compilation config for aarch64 bare metal
├── apps/
│   └── infer-daemon/      # (stub) future user-space pipeline daemon
├── host-tests/            # std-enabled property/unit tests (queues, allocators, ...)
├── kernel/                # microkernel crate (no_std)
│   ├── src/arch/          # architecture-specific support
│   ├── src/blk_virtio.rs  # virtio-blk driver (stub)
│   ├── src/net_virtio.rs  # virtio-net driver (stub)
│   └── ...
├── rt/                    # (stub) runtime crate for jobs/pipelines
├── tools/                 # automation and harness scripts
└── README.md
```

## Milestones

- **M2** – Lock-free SPSC/SPMC queues, typed region arenas, host-side queue/region tests, in-VM queue+region self-tests (checksum + region probe).
- **M3** – EDF/round-robin scheduler scaffolding with actor stubs, host validation, kernel boot scheduler smoke.
- **M4** – Syscall ABI skeleton, region alloc free path, user-mode shim in `apps/infer-daemon`.
- **M5** – Runtime crate with lock-free pipeline registry, CPU step primitives, unit tests.
- **M6** – Virtio-blk driver skeleton + raw image tooling (payload embedding, DMA rings).
- **M7** – Virtio-net queue provisioning and UDP harness tooling.
- **M8** – Telemetry counters + ring trace buffer with UART dump helpers.
- **M9** – Packaging scripts for KVM microVM (build + run helpers).
- **M1** – Timer API with `now_ns()`/`sleep_for_ms()`, boot-time delta logging, tickless idle loop, host-side property tests for time math.
- **M0** – Repository restructured, HVF boot verified, UART harness scripted.

A running CHANGELOG is maintained below.

## Troubleshooting

- `qemu-system-aarch64: command not found` – ensure Homebrew QEMU is installed and `PATH` includes `/opt/homebrew/bin`.
- `HVF does not support providing Virtualization extensions` – remove `virtualization=on` from the machine string (already done in scripts).
- Need interactive debug: `./tools/run-qemu-debug.sh` exposes a GDB stub on `tcp::1234` and waits in reset with `-S`.

## Tools

- `tools/run-qemu.sh` – build & launch the kernel under HVF.
- `tools/run-qemu-debug.sh` – same but paused with a GDB stub.
- `tools/mkimg.sh` – create raw disk images (future virtio-blk support).
- `tools/mkimg.sh` – create raw disk images, optional payload embedding for virtio-blk tests.
- `tools/uart-expect.py` – stream parser for acceptance checks.
- `tools/send-udp.py` – send UDP payloads to a virtio-net guest (test harness).
- `tools/build-microvm.sh` – package kernel/disk assets into `dist/` for microVM runs.
- `tools/run-kvm.sh` – launch Noesis-OS under QEMU/KVM on Linux hosts (requires privileges).

## Tests

- Host-side timer + queue + region math: `cargo test -p noesis-host-tests`
- Full HVF smoke (includes queue/region self-tests):

  ```bash
  ./tools/smoke.py --timeout 20
  ```

## Packaging & MicroVM

```bash
./tools/build-microvm.sh
```

Artifacts land in `dist/`. On a Linux/KVM host:

```bash
./tools/run-kvm.sh
```

## CHANGELOG

- **M2** – SPSC/SPMC queues with 100k-roundtrip self-test, typed region arenas with boot probe, host queue/region tests.
- **M1** – Timer API (`now_ns`, `sleep_for_ms`), boot delta logging, tickless idle, host timer property tests.
- **M0** – Restructured into multi-crate workspace, added UART expect harness, verified HVF boot banner.
