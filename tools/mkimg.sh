#!/usr/bin/env bash
set -euo pipefail

if [[ $# -lt 1 ]]; then
  cat <<USAGE >&2
Usage: $0 <output.img> [--size-mb N] [--payload FILE] [--offset-bytes N]
Creates a raw disk image for virtio-blk experiments.
USAGE
  exit 1
fi

OUT="$1"
shift || true

SIZE_MB=64
PAYLOAD=""
OFFSET=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --size-mb)
      SIZE_MB="$2"
      shift 2
      ;;
    --payload)
      PAYLOAD="$2"
      shift 2
      ;;
    --offset-bytes)
      OFFSET="$2"
      shift 2
      ;;
    *)
      echo "[Noesis-OS] mkimg: unknown flag $1" >&2
      exit 1
      ;;
  esac
done

NOESIS_OUT="$OUT" \
NOESIS_SIZE="$SIZE_MB" \
NOESIS_PAYLOAD="$PAYLOAD" \
NOESIS_OFFSET="$OFFSET" \
python3 - <<'PY'
import os
out = os.environ['NOESIS_OUT']
size_mb = int(os.environ['NOESIS_SIZE'])
payload = os.environ.get('NOESIS_PAYLOAD')
offset = int(os.environ['NOESIS_OFFSET'])
size_bytes = size_mb * 1024 * 1024
with open(out, 'wb') as f:
    f.truncate(size_bytes)
if payload:
    payload_path = payload
    if not payload_path:
        payload_path = None
    if payload_path and os.path.exists(payload_path):
        with open(out, 'r+b') as dst, open(payload_path, 'rb') as src:
            dst.seek(offset)
            dst.write(src.read())
        print(f"[Noesis-OS] Embedded payload {payload_path} at offset {offset}")
    elif payload_path:
        print(f"[Noesis-OS] Warning: payload {payload_path} not found", flush=True)
print(f"[Noesis-OS] Created raw disk {out} ({size_mb} MiB)")
PY
