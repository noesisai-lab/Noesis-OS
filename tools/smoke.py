#!/usr/bin/env python3
"""Noesis-OS smoke harness with deterministic timeout and cleanup."""

import argparse
import os
import signal
import subprocess
import sys
import time
from pathlib import Path


def terminate(proc: subprocess.Popen) -> None:
    if proc.poll() is not None:
        return
    proc.send_signal(signal.SIGTERM)
    try:
        proc.wait(timeout=3)
    except subprocess.TimeoutExpired:
        proc.kill()
        proc.wait()


def run_smoke(timeout: float, expect: str, quiet: bool) -> int:
    root = Path(__file__).resolve().parent.parent
    kernel = root / "target" / "aarch64-unknown-none" / "release" / "noesis-kernel"

    build = subprocess.run(
        [
            "cargo",
            "build",
            "--release",
            "--manifest-path",
            str(root / "Cargo.toml"),
            "--target",
            "aarch64-unknown-none",
            "-p",
            "noesis-kernel",
            "--bin",
            "noesis-kernel",
        ],
        check=False,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
    )
    if build.returncode != 0:
        sys.stdout.write(build.stdout)
        sys.stdout.flush()
        return build.returncode

    qemu_cmd = [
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
        str(kernel),
    ]

    proc = subprocess.Popen(
        qemu_cmd,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
        bufsize=1,
    )

    assert proc.stdout is not None
    deadline = time.monotonic() + max(timeout, 1.0)
    found = False

    try:
        for line in proc.stdout:
            if not quiet:
                sys.stdout.write(line)
                sys.stdout.flush()
            if expect in line:
                found = True
                break
            if time.monotonic() > deadline:
                break
    finally:
        terminate(proc)

    if found:
        print(f"[Noesis-OS] smoke PASS: saw '{expect}'", file=sys.stderr)
        return 0

    print(f"[Noesis-OS] smoke FAIL: timeout waiting for '{expect}'", file=sys.stderr)
    return 1


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--timeout", type=float, default=15.0, help="Timeout in seconds")
    parser.add_argument("--expect", default="[Noesis-OS] QUEUE_SELFTEST PASS", help="String to look for")
    parser.add_argument("--quiet", action="store_true", help="Silence UART output")
    args = parser.parse_args()

    return run_smoke(args.timeout, args.expect, args.quiet)


if __name__ == "__main__":
    sys.exit(main())
