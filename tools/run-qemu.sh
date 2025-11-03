#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
export RUSTFLAGS="-C target-cpu=native"

pushd "$ROOT" >/dev/null

# Build kernel
cargo build --release --target aarch64-unknown-none -p noesis-kernel

KERN="$ROOT/target/aarch64-unknown-none/release/noesis-kernel"

# Run in QEMU with Apple HVF accelerator
qemu-system-aarch64 \
  -machine virt,gic-version=3 \
  -accel hvf \
  -cpu host \
  -m 256 \
  -nographic \
  -serial mon:stdio \
  -kernel "$KERN"

popd >/dev/null
chmod +x tools/run-qemu.sh
