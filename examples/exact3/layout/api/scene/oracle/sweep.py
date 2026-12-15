"""Reproduce the supplemental kmutate sample without changing any checkout."""
from collections import Counter
import csv
import os
from pathlib import Path
import subprocess


def key(row):
    return tuple(row[k] for k in ("file", "line", "was", "became"))


def scan(out, prod):
    files = [Path(p) for p in Path("SOURCES").read_text().split()]
    suffix = "\n".join(p.read_text() for p in files)
    assert prod.endswith(suffix)
    prefix = out / "producers.lsrk"
    prefix.write_text(prod[:-len(suffix)])
    env = dict(os.environ, SCENE_PREFIX=str(prefix), SCENE_BASE=str(out/"scene.lsrk"))
    with open("mutation-survivors.tsv") as f:
        documented = Counter(map(key, csv.DictReader(f, delimiter="\t")))
    accepted = Counter()
    for file in files:
        command = f"python3 -B oracle/fault.py {file.stem}"
        if "LANE_ROOT" in env and (Path(env["LANE_ROOT"])/"lane-env.sh").is_file():
            command = '. "$LANE_ROOT/lane-env.sh"; ' + command
        report = out / (file.stem + ".tsv")
        report.unlink(missing_ok=True)
        result = subprocess.run(["kmutate", file, "--root", ".", "--seed", "1",
            "--max", "40", "--jobs", env.get("SCENE_MUTATION_JOBS","1"), "--run", command, "--out", report], env=env)
        if not report.exists():
            result.check_returncode()
        with report.open() as f:
            rows = list(csv.DictReader(f, delimiter="\t"))
        assert len(rows) == 40
        assert all(r["result"] in {"SURVIVED", "refused"} for r in rows)
        accepted.update(key(r) for r in rows if r["result"] == "SURVIVED")
        print(report, flush=True)
    assert not accepted - documented, accepted - documented
