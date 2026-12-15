"""Reject measurements that span a coordinated compiler replacement."""
from hashlib import sha256
import json
import os
from pathlib import Path
import sys


def identity():
    def digest(name):
        return sha256(Path(os.environ[name]).read_bytes()).hexdigest()
    return dict(compiler_pin=os.environ["K_PIN"], compiler_sha256=digest("LASER"),
                checker_sha256=digest("LASER_LEAN_CHECK"))


def verify(start):
    current = identity()
    if start != current:
        changed = ", ".join(k for k in current if start.get(k) != current[k])
        raise RuntimeError(f"toolchain changed during check ({changed}), discard this run")


if __name__ == "__main__":
    action, filename = sys.argv[1:]
    path = Path(filename)
    if action == "start":
        path.write_text(json.dumps(identity(), indent=2) + "\n")
    elif action == "verify":
        verify(json.loads(path.read_text()))
    else:
        raise SystemExit("usage: compiler_guard.py start|verify PATH")
