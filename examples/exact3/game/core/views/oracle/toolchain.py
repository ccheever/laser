"""Refuse an inherited revision or tool replacement across a run."""
import hashlib
import json
import os
from pathlib import Path
import re
import sys


def identity():
    supplied = os.getenv("K_PIN") or os.getenv("LASER_PIN") or os.getenv("COMPILER_PIN")
    pin = Path(os.environ.get("KPORT", ".")) / "compiler-pin"
    current = pin.read_text().strip() if pin.exists() else supplied
    if not current or not re.fullmatch("[0-9a-f]{40}", current):
        raise SystemExit("Set K_PIN to the full compiler revision")
    for name in ("K_PIN", "LASER_PIN", "COMPILER_PIN"):
        if os.getenv(name) and os.environ[name] != current:
            raise SystemExit(f"{name} disagrees with compiler revision {current}")
    def digest(name):
        return hashlib.sha256(Path(os.environ[name]).read_bytes()).hexdigest()
    return dict(compiler=current, binary_sha256=digest("LASER"),
                lean_sha256=digest("LASER_LEAN_CHECK"))


def verify():
    before = json.loads(Path("toolchain.json").read_text())
    if before != identity():
        raise SystemExit("Compiler, Lean checker or revision changed during check")
    for binding in (Path("abi/views.rs"), Path("combined/combined.rs")):
        if binding.is_file():
            first = binding.read_text().splitlines()[0]
            match = re.search(r"\(git ([0-9a-f]+)\)", first)
            if not match or not before["compiler"].startswith(match[1]):
                raise SystemExit(f"Wrong compiler for {binding}: {first}")
    return before


if __name__ == "__main__":
    if sys.argv[1] == "start":
        Path("toolchain.json").write_text(json.dumps(identity()) + "\n")
    else:
        verify()
