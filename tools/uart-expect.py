#!/usr/bin/env python3
"""Simple UART log matcher for Noesis-OS bring-up tests."""

import argparse
import select
import sys
import time

def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--expect", required=True, help="Substring to wait for in the UART stream")
    parser.add_argument("--timeout", type=float, default=20.0, help="Timeout in seconds (default: 20s)")
    parser.add_argument("--quiet", action="store_true", help="Do not mirror UART to stdout")
    args = parser.parse_args()

    expect = args.expect
    deadline = None if args.timeout <= 0 else time.monotonic() + args.timeout
    buffer: list[str] = []
    window = ""

    stdin_fd = sys.stdin.fileno()

    while True:
        if deadline is not None:
            remaining = deadline - time.monotonic()
            if remaining <= 0:
                break
        else:
            remaining = None

        ready, _, _ = select.select([stdin_fd], [], [], remaining)
        if not ready:
            break

        chunk = sys.stdin.read(1024)
        if chunk == "":
            break

        if not args.quiet:
            sys.stdout.write(chunk)
            sys.stdout.flush()

        buffer.append(chunk)
        if len(buffer) > 8:
            buffer.pop(0)
        window = "".join(buffer)
        if expect in window:
            print(f"[Noesis-OS] uart-expect PASS: found '{expect}'", file=sys.stderr)
            return 0

    print(f"[Noesis-OS] uart-expect FAIL: missing '{expect}'", file=sys.stderr)
    return 1


if __name__ == "__main__":
    sys.exit(main())
