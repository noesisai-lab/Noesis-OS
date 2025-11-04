#!/usr/bin/env python3
"""Send UDP payloads to a Noesis-OS instance (virtio-net)."""

import argparse
import socket
import sys
import time


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("host", help="Destination host", nargs="?", default="127.0.0.1")
    parser.add_argument("port", type=int, help="Destination UDP port")
    parser.add_argument("payload", help="Payload to send")
    parser.add_argument("--count", type=int, default=1, help="Number of datagrams to send")
    parser.add_argument("--interval", type=float, default=0.1, help="Seconds between sends")
    parser.add_argument("--expect", help="If set, wait for a reply containing this substring")
    parser.add_argument("--timeout", type=float, default=1.0, help="Receive timeout")
    args = parser.parse_args()

    sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    sock.settimeout(args.timeout)

    payload = args.payload.encode()
    dest = (args.host, args.port)

    for _ in range(args.count):
        sock.sendto(payload, dest)
        if args.expect:
            try:
                data, _ = sock.recvfrom(4096)
                if args.expect.encode() not in data:
                    print("[Noesis-OS] UDP mismatch", file=sys.stderr)
                    return 1
            except socket.timeout:
                print("[Noesis-OS] UDP timeout", file=sys.stderr)
                return 1
        time.sleep(args.interval)

    print("[Noesis-OS] UDP payloads sent")
    return 0


if __name__ == "__main__":
    sys.exit(main())
