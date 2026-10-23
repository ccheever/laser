#!/usr/bin/env python3
"""Bind the exact stdin bytes consumed by the Rust AST bridge to SHA256."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys


def main():
    args = sys.argv[1:]
    complete = "--complete" in args
    if complete:
        args.remove("--complete")
    if len(args) != 1:
        raise SystemExit("usage: extract.py [--complete] SOURCE.lsr")
    path = Path(args[0])
    source = path.read_bytes()
    binary = Path(__file__).resolve().parent / "target/debug/codec-bridge"
    command = [str(binary), str(path), "--stdin"]
    if complete:
        command.append("--complete")
    result = subprocess.run(command, input=source,
                            capture_output=True)
    if result.returncode:
        sys.stderr.buffer.write(result.stderr)
        raise SystemExit(result.returncode)
    ir = json.loads(result.stdout)
    ir["source"]["sha256"] = hashlib.sha256(source).hexdigest()
    if complete:
        canonical = json.dumps(ir, sort_keys=True, separators=(",", ":")).encode()
        ir["ir_sha256"] = hashlib.sha256(canonical).hexdigest()
    print(json.dumps(ir, sort_keys=True, separators=(",", ":")))


if __name__ == "__main__":
    main()
