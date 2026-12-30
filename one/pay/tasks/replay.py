"""Replay both deliveries with frozen and ABI-correct checks, plus crossed controls."""
import argparse
import ctypes
import hashlib
import json
import os
import platform
from pathlib import Path
import subprocess
import sys
import tempfile

from artifacts import COMBINED, HERE, restore, verified


def run(checker, phase, library):
    p = subprocess.run([sys.executable, "-B", checker, "--phase", str(phase), library],
                       capture_output=True, text=True, timeout=40)
    try:
        answer = json.loads(p.stdout)
    except ValueError:
        raise RuntimeError("checker did not return one JSON result") from None
    if "detail" in answer:
        answer["detail"] = answer["detail"].strip().splitlines()[-1]
    return {"exit": p.returncode, "answer": answer}


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("phase1", type=Path)
    p.add_argument("phase2", type=Path)
    a = p.parse_args()
    libraries = [a.phase1.resolve(strict=True), a.phase2.resolve(strict=True)]
    os.umask(0o077)
    verified()
    result = {"commitment": COMBINED, "system": platform.system(), "machine": platform.machine(),
              "abi_bytes": {"size_t": ctypes.sizeof(ctypes.c_size_t), "uint32_t": ctypes.sizeof(ctypes.c_uint32)},
              "libraries_sha256": [hashlib.sha256(x.read_bytes()).hexdigest() for x in libraries], "checks": []}
    with tempfile.TemporaryDirectory(prefix=".replay-", dir=HERE) as td:
        originals = restore(Path(td) / "originals")
        for phase, library in enumerate(libraries, 1):
            for label, checker in [("frozen", originals / "checker.py"), ("size_t", HERE / "checker_size_t.py")]:
                got = run(checker, phase, library)
                if got["exit"] or got["answer"] != {"phase": phase, "checks": 2514, "passed": True}:
                    raise RuntimeError(f"phase {phase} {label} failed: {got}")
                result["checks"].append({"phase": phase, "checker": label, **got})
        for phase, library in [(1, libraries[1]), (2, libraries[0])]:
            got = run(HERE / "checker_size_t.py", phase, library)
            answer = got["answer"]
            if (got["exit"] != 1 or answer.get("worker_status") != 1 or
                    answer.get("detail") != "AssertionError: scanner case 20" or
                    answer.get("phase") != phase or answer.get("passed") is not False):
                raise RuntimeError(f"crossed phase did not fail at the expected probe: {got}")
            result["checks"].append({"phase": phase, "checker": "size_t", "crossed_delivery": True, **got})
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
