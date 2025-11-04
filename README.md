# Noesis-OS

Noesis-OS è un microkernel bare-metal ARM64 pensato per inference in tempo reale e carichi massivi di calcolo parallelo su dispositivi edge e microVM. La codebase, scritta in Rust `no_std`, privilegia un Trusted Computing Base minimale, IPC zero-copy e telemetria a bassa latenza così da mettere l’hardware a disposizione diretta dei workload AI.

## Caratteristiche principali

- **Boot immediato su QEMU/HVF**: linker script personalizzato, bootstrap Assembly (`start.S`) e stack statica.
- **Timer & telemetria**: lettura CNTFRQ/CNTVCT, `now_ns()/sleep_until()`, trace ring buffer e contatori atomici per code/regioni.
- **IPC lock-free**: code SPSC e SPMC padroneggiano l’ownership dei buffer, ready per integrazione zero-copy.
- **Scheduler ibrido**: EDF per attori real-time e RR per best-effort, con API già esposte per lifecycle esteso.
- **Runtime pipeline**: registro di pipeline fino a 8 step, step CPU (es. `step_add_u8`) e unit test ospitati in `rt/`.
- **Driver virtio**: scaffolding blk/net (setup queue e DMA descriptors) per portare modello e rete dentro la VM.
- **Packaging microVM**: script per produrre immagine raw e lanciare il kernel sotto KVM su host Linux.

## Requisiti & setup rapido (macOS Apple Silicon)

```bash
brew update && brew install qemu llvm cmake ninja
/bin/bash -c "$(curl -fsSL https://sh.rustup.rs)" -s -- -y
source "$HOME/.cargo/env"
rustup default stable
rustup target add aarch64-unknown-none
```

## Build, test e smoke end-to-end

Test host-side (unit/property):

```bash
cargo test -p noesis-host-tests
cargo test -p noesis-rt
```

Smoke HVF (UART banner + self-test code/region):

```bash
./tools/smoke.py --timeout 20
```

Output atteso:

```text
[Noesis-OS] boot...
[Noesis-OS] CNTFRQ_HZ: <freq>, CNTVCT: <ticks>
[Noesis-OS] BOOT_DELTA: <nanoseconds>
[Noesis-OS] QUEUE_SELFTEST PASS
```

MicroVM packaging (dist/):

```bash
./tools/build-microvm.sh
```

Esecuzione su host Linux/KVM (richiede privilegi):

```bash
./tools/run-kvm.sh
```

## Struttura del repository

```
noesis-os/
├── kernel/          # microkernel Rust + assembly bootstrap
│   ├── arch/        # helper specifici AArch64
│   ├── blk_virtio.rs / net_virtio.rs
│   ├── sched.rs / actor.rs / syscall.rs
│   └── trace.rs     # telemetry & tracing
├── common/          # librerie condivise (queue, regioni, scheduler)
├── rt/              # runtime job/pipeline (no_std)
├── apps/infer-daemon# shim userland (svc 0)
├── host-tests/      # test std (queue, region, scheduler)
└── tools/           # script build/run/smoke/packaging
```

## Strumenti principali

- `tools/run-qemu.sh` / `tools/run-qemu-debug.sh` – boot rapido con HVF/GDB stub.
- `tools/smoke.py` – esegue build + QEMU e verifica il banner.
- `tools/mkimg.sh` – crea immagini raw e incorpora payload (es. modello).
- `tools/send-udp.py` – harness per virtio-net (UDP echo/test).
- `tools/build-microvm.sh` & `tools/run-kvm.sh` – pipeline di packaging e run su Linux/KVM.
- `tools/uart-expect.py` – parser UART riutilizzabile in CI.

## Stato del progetto / Milestones

| ID  | Contenuto | Stato |
|-----|-----------|:-----:|
| M0  | Workspace Rust + harness HVF | ✅ |
| M1  | Timer API (`now_ns`, `sleep_for_ms`), idle tickless | ✅ |
| M2  | Queue SPSC/SPMC + region allocator + self-test | ✅ |
| M3  | Scheduler EDF/RR + actor stubs | ✅ |
| M4  | ABI syscall a 6 entry + shim userland | ✅ |
| M5  | Runtime pipeline registry + step CPU | ✅ |
| M6  | Virtio-blk setup + tooling immagini | ✅ |
| M7  | Virtio-net queue provisioning + UDP harness | ✅ |
| M8  | Telemetria counters + trace ring buffer | ✅ |
| M9  | Packaging microVM KVM | ✅ |

## Troubleshooting

- `qemu-system-aarch64: command not found` → assicurarsi che Homebrew QEMU sia nel `PATH`.
- `HVF does not support providing Virtualization extensions` → il flag `virtualization=on` è già rimosso; reinstallare QEMU se l’errore persiste.
- Debug interattivo → `./tools/run-qemu-debug.sh` avvia QEMU in pausa con GDB stub su `tcp::1234`.
- Per test UDP assicurarsi che il port forwarding (`hostfwd=udp::5555-:5555`) non sia occupato.

## Licenza

Noesis-OS è distribuito con licenza [MIT](./LICENSE).
