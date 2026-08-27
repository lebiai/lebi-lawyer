#!/usr/bin/env python3
"""Issue a lebi-AI license token (LEBI1.*).

Requires: pip install pynacl

Default signing seed matches the public key embedded in hermes-core
(dev key — replace both for production).

Usage:
  python3 scripts/issue-license.py --days 365
  python3 scripts/issue-license.py --days 90 --plan quarter --lic-id order-42
  LEBI_LICENSE_SEED_HEX=... python3 scripts/issue-license.py --days 30
"""

from __future__ import annotations

import argparse
import base64
import json
import os
import sys
import time
import uuid

# Dev seed paired with PUBLIC_KEY in crates/hermes-core/src/license.rs
DEFAULT_SEED_HEX = (
    "b36dd8c9e235b0e3097f9729c145190d7807f314a30ab529527cf0ecbd1f233b"
)


def b64url(data: bytes) -> str:
    return base64.urlsafe_b64encode(data).decode("ascii").rstrip("=")


def main() -> int:
    try:
        from nacl.signing import SigningKey
    except ImportError:
        print("Install PyNaCl: pip install pynacl", file=sys.stderr)
        return 1

    p = argparse.ArgumentParser(description="Issue lebi-AI license token")
    p.add_argument("--days", type=int, required=True, help="Validity length in days from now")
    p.add_argument("--plan", default=None, help="Optional plan label (month/quarter/year)")
    p.add_argument("--lic-id", default=None, help="Optional license id for your ledger")
    p.add_argument(
        "--seed-hex",
        default=os.environ.get("LEBI_LICENSE_SEED_HEX", DEFAULT_SEED_HEX),
        help="32-byte Ed25519 seed hex (or LEBI_LICENSE_SEED_HEX)",
    )
    args = p.parse_args()

    seed = bytes.fromhex(args.seed_hex.strip())
    if len(seed) != 32:
        print("seed must be 32 bytes hex", file=sys.stderr)
        return 1

    now = int(time.time())
    exp = now + args.days * 86400
    payload = {
        "product": "lebi-ai",
        "exp": exp,
        "iat": now,
        "lic_id": args.lic_id or str(uuid.uuid4()),
    }
    if args.plan:
        payload["plan"] = args.plan

    raw = json.dumps(payload, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
    sk = SigningKey(seed)
    sig = sk.sign(raw).signature
    token = f"LEBI1.{b64url(raw)}.{b64url(sig)}"
    print(token)
    print(
        f"# exp={time.strftime('%Y-%m-%d %H:%M:%S UTC', time.gmtime(exp))} "
        f"lic_id={payload['lic_id']}",
        file=sys.stderr,
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
