#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
KERNEL_BIN="$ROOT/target/aarch64-unknown-none/release/noesis-kernel"

cargo build --release --manifest-path "$ROOT/Cargo.toml" --target aarch64-unknown-none -p noesis-kernel --bin noesis-kernel

exec qemu-system-aarch64 \
  -machine virt,gic-version=3 \
  -accel hvf \
  -cpu host \
  -m 256 \
  -nographic \
  -serial mon:stdio \
  -kernel "$KERNEL_BIN"
