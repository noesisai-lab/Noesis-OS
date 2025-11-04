#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DIST="$ROOT/dist"
KERNEL="$DIST/noesis-kernel.bin"
DISK="$DIST/noesis-disk.img"

if [[ ! -f "$KERNEL" ]]; then
  echo "[Noesis-OS] run-kvm: missing $KERNEL (run tools/build-microvm.sh)" >&2
  exit 1
fi

if [[ ! -f "$DISK" ]]; then
  echo "[Noesis-OS] run-kvm: missing $DISK (run tools/build-microvm.sh)" >&2
  exit 1
fi

exec qemu-system-aarch64 \
  -machine virt,gic-version=3 \
  -accel kvm \
  -cpu host \
  -m 256 \
  -nographic \
  -serial mon:stdio \
  -kernel "$KERNEL" \
  -drive if=none,id=drive0,file="$DISK",format=raw \
  -device virtio-blk-device,drive=drive0 \
  -device virtio-net-device,netdev=net0 \
  -netdev user,id=net0,hostfwd=udp::5555-:5555
