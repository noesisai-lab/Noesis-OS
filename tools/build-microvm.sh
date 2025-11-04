#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DIST="$ROOT/dist"
KERNEL_BIN="$ROOT/target/aarch64-unknown-none/release/noesis-kernel"
DISK_IMAGE="$DIST/noesis-disk.img"
MODEL_BLOB="$DIST/model.blob"

mkdir -p "$DIST"

cargo build --release --manifest-path "$ROOT/Cargo.toml" --target aarch64-unknown-none -p noesis-kernel --bin noesis-kernel

cp "$KERNEL_BIN" "$DIST/noesis-kernel.bin"

echo "[Noesis-OS] kernel staged at $DIST/noesis-kernel.bin"

if [[ -f "$ROOT/model.blob" ]]; then
  cp "$ROOT/model.blob" "$MODEL_BLOB"
  echo "[Noesis-OS] Copied existing model blob"
else
  head -c 4096 /dev/zero > "$MODEL_BLOB"
  echo "[Noesis-OS] Wrote placeholder model blob ($MODEL_BLOB)"
fi

"$ROOT/tools/mkimg.sh" "$DISK_IMAGE" --size-mb 64 --payload "$MODEL_BLOB" --offset-bytes 0
