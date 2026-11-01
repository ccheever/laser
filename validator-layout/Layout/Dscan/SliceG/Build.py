#!/usr/bin/env python3
"""[observed] Serial, guarded build of only the new Slice G proof modules."""
# @ref LLP 0002.003#34-producers — build the staged checker proof serially, one Lean process at a time.

from datetime import datetime, timezone
from pathlib import Path
import json
import os
import re
import subprocess
import sys
import time


HERE = Path(__file__).resolve().parent
PACKAGE = HERE.parents[2]
OUTPUT = PACKAGE / ".lake/build/lib/lean/Layout/Dscan/SliceG"
GUARD = Path.home() / "projects/laser-lanes/_orch/lean-guard.py"
DEADLINE = datetime(2026, 11, 1, 21, 0, tzinfo=timezone.utc).timestamp()
DEFAULT_MODULES = [
    "Words", "Map", "Getters", "FastCheck", "Finite", "Ranges", "PinnedOld", "Assemble",
    "PartitionChecks", "MapLookup", "Hint", "Searched", *[f"Blocks{i:02d}" for i in range(30)], "Blocks", "Suffix", "Proof",
]


def main():
    args = sys.argv[1:]
    clean = "--clean" in args
    args = [arg for arg in args if arg != "--clean"]
    modules = args or DEFAULT_MODULES
    assert all(re.fullmatch(r"[A-Za-z][A-Za-z0-9]*", module) for module in modules)
    assert Path.cwd().resolve() == PACKAGE, "Run only from validator-layout/"
    OUTPUT.mkdir(parents=True, exist_ok=True)
    if clean:
        for module in modules:
            (OUTPUT / f"{module}.olean").unlink(missing_ok=True)
    results = []
    record = PACKAGE / "raw/G-build.json"
    env = {**os.environ, "LAKE_JOBS": "1", "LEAN_NUM_THREADS": "1"}
    for index, module in enumerate(modules):
        assert time.time() < DEADLINE, "Reached lane stop time"
        source = f"Layout/Dscan/SliceG/{module}.lean"
        log = f"raw/G-build-{module}.log"
        command = [
            sys.executable, str(GUARD), log, "lake", "--offline", "env", "lean",
            "-M", "30000", "-j", "1", "-o", str(OUTPUT / f"{module}.olean"), source,
        ]
        started = time.time()
        print(f"{datetime.now(timezone.utc).isoformat()} {index+1}/{len(modules)} {module}", flush=True)
        child = subprocess.Popen(command, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        current = {
            "module": module, "command": command, "guardPid": child.pid,
            "startedUtc": datetime.now(timezone.utc).isoformat(), "status": "running",
        }
        record.write_text(json.dumps(results + [current], indent=2) + "\n")
        while child.poll() is None:
            if time.time() >= DEADLINE:
                child.terminate()
                break
            time.sleep(0.2)
        output, _ = child.communicate()
        print(output.strip(), flush=True)
        current.update(status="passed" if child.returncode == 0 else "failed",
                       exitCode=child.returncode, seconds=round(time.time()-started, 2),
                       guardOutput=output.strip())
        results.append(current)
        record.write_text(json.dumps(results, indent=2) + "\n")
        if child.returncode:
            return child.returncode
    print(f"{len(results)} modules passed in {sum(row['seconds'] for row in results):.2f}s", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
