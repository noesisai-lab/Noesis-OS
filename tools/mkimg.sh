#!/usr/bin/env bash
set -euo pipefail

if [[ $# -lt 1 || $# -gt 2 ]]; then
  echo "Usage: $0 <output.img> [size-mb]" >&2
  exit 1
fi

OUT=$1
SIZE_MB=${2:-64}

if ! command -v qemu-img >/dev/null 2>&1; then
  echo "[Noesis-OS] qemu-img not found; install via Homebrew (brew install qemu)." >&2
  exit 1
fi

qemu-img create -f raw "$OUT" "${SIZE_MB}M"

echo "[Noesis-OS] Created raw disk image $OUT (${SIZE_MB} MiB)."
