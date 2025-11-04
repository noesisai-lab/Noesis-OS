#!/usr/bin/env bash
set -euo pipefail

TIMEOUT=10
EXTRA_ARGS=()

while [[ $# -gt 0 ]]; do
  case "$1" in
    --timeout)
      TIMEOUT="$2"
      shift 2
      ;;
    --no-timeout)
      TIMEOUT=0
      shift
      ;;
    --)
      shift
      EXTRA_ARGS+=("$@")
      break
      ;;
    *)
      EXTRA_ARGS+=("$1")
      shift
      ;;
  esac
done

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
KERNEL_BIN="$ROOT/target/aarch64-unknown-none/release/noesis-kernel"

cargo build --release --manifest-path "$ROOT/Cargo.toml" --target aarch64-unknown-none -p noesis-kernel --bin noesis-kernel

if [[ "$TIMEOUT" == "0" ]]; then
  if [[ ${#EXTRA_ARGS[@]} -gt 0 ]]; then
    exec qemu-system-aarch64 \
      -machine virt,gic-version=3 \
      -accel hvf \
      -cpu host \
      -m 256 \
      -nographic \
      -serial mon:stdio \
      -kernel "$KERNEL_BIN" \
      "${EXTRA_ARGS[@]}"
  else
    exec qemu-system-aarch64 \
      -machine virt,gic-version=3 \
      -accel hvf \
      -cpu host \
      -m 256 \
      -nographic \
      -serial mon:stdio \
      -kernel "$KERNEL_BIN"
  fi
fi

cmd=(python3 - "$TIMEOUT" "$KERNEL_BIN")
if [[ ${#EXTRA_ARGS[@]} -gt 0 ]]; then
  cmd+=("${EXTRA_ARGS[@]}")
fi

"${cmd[@]}" <<'PY'
import os
import signal
import subprocess
import sys
import time

args = sys.argv[1:]
if len(args) < 2:
    print("[Noesis-OS] run-qemu: usage error", file=sys.stderr)
    sys.exit(2)

timeout = float(args[0])
kernel = args[1]
extra = args[2:]

cmd = [
    "qemu-system-aarch64",
    "-machine",
    "virt,gic-version=3",
    "-accel",
    "hvf",
    "-cpu",
    "host",
    "-m",
    "256",
    "-nographic",
    "-serial",
    "mon:stdio",
    "-kernel",
    kernel,
] + extra

proc = subprocess.Popen(cmd)
try:
    proc.wait(timeout=timeout)
    sys.exit(proc.returncode)
except subprocess.TimeoutExpired:
    proc.send_signal(signal.SIGTERM)
    try:
        proc.wait(timeout=3)
    except subprocess.TimeoutExpired:
        proc.kill()
        proc.wait()
    print(f"[Noesis-OS] run-qemu timeout after {timeout}s", file=sys.stderr)
    sys.exit(124)
PY
