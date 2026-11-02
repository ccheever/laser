#!/usr/bin/env python3
"""[observed] Use the unchanged stage-0 measure.py with this lane's raw directory.
Usage from repo root: python3 validator-checkcost/measure.py TAG PACKAGE -- CMD...
"""
import datetime
import importlib.util
import json
import os
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location("stage0_measure", ROOT / "showcase/checking/measure.py")
measure = importlib.util.module_from_spec(spec)
spec.loader.exec_module(measure)
measure.RAW = ROOT / "raw/ck1a"
progress = ROOT.parent / "sc-cc0-build/raw/cc0b/progress.txt"

def load():
    return {"utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
            "side_build": progress.read_text() if progress.exists() else "absent"}

if __name__ == "__main__":
    if sys.argv[1:2] == ["--runner"]:
        sys.exit(measure.main())
    os.environ.setdefault("CC0_DEADLINE_UTC", "2026-11-02T19:18:16+00:00")
    tag = sys.argv[1]
    record = {"start": load()}
    try:
        rc = measure.main()
    finally:
        record["end"] = load()
        (measure.RAW / (tag + "-load.json")).write_text(json.dumps(record, indent=2) + "\n")
    sys.exit(rc)
