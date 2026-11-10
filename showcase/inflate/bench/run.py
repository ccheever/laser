#!/usr/bin/env python3
"""Verify the frozen bytes, interleave all arms, and retain run/load provenance."""
import datetime
import hashlib
import json
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent
EXT = HERE.parents[2].parent / "_src/a0"


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    if len(sys.argv) != 3 or sys.argv[1] not in ["parity", "heldout"]:
        raise SystemExit("run.py parity|heldout session-name")
    split, name = sys.argv[1:]
    path = HERE / "recorded" / name
    if path.exists(): raise SystemExit("Refusing to overwrite a recording")
    manifest = HERE / "corpus.jsonl"
    freeze = json.loads((HERE / "recorded/freeze.json").read_text())
    assert sha(manifest) == freeze["manifest_sha256"]
    rows = [json.loads(s) for s in manifest.read_text().splitlines()]
    binary = EXT / "build/inflate-bench"
    build = json.loads((HERE / "recorded/build.json").read_text())
    assert sha(binary) == build["files"][str(binary.relative_to(HERE.parents[2].parent))]
    for row in rows:
        for field in ["input", "raw", "output"]:
            assert sha(EXT / row[field]) == row[field + "_sha256"]
    env = {"type": "environment", "start_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
           "split": split, "session": name, "binary_sha256": sha(binary), "manifest_sha256": sha(manifest),
           "uptime": subprocess.check_output(["uptime"], text=True).strip(),
           "uname": subprocess.check_output(["uname", "-a"], text=True).strip(),
           "cpu": subprocess.check_output(["sysctl", "-n", "machdep.cpu.brand_string"], text=True).strip()}
    path.mkdir()
    (path / "environment.json").write_text(json.dumps(env, indent=2) + "\n")
    for row in rows:
        if row["split"] != split: continue
        result = subprocess.run([str(binary), str(EXT / row["input"]), str(EXT / row["output"])],
                                capture_output=True, text=True, check=True)
        cell = row["family"] + "-" + str(row["level"])
        with (path / (cell + ".jsonl")).open("a") as out:
            for line in result.stdout.splitlines():
                sample = {**json.loads(line), "id": row["id"], "family": row["family"], "level": row["level"], "split": split}
                out.write(json.dumps(sample) + "\n")
        print(name, row["id"], flush=True)
    env["end_utc"] = datetime.datetime.now(datetime.timezone.utc).isoformat()
    (path / "environment.json").write_text(json.dumps(env, indent=2) + "\n")


if __name__ == "__main__":
    main()
