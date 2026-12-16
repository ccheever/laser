"""Sweep only the portable hook graph, with a content-bound result."""
import csv
from hashlib import sha256
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

import check
import compiler_guard
import replay


def survey():
    group = Path("controls")
    inputs = [group / f for f in (group / "order").read_text().splitlines()]
    inputs += [Path(f) for f in replay.DEPS]
    inputs += [Path("oracle") / f for f in ("vectors.jsonl", "replay.py", "plan.py", "native_report.py")]
    inputs += [group / "oracle" / f for f in ("limits.lsrk", "sweep.py", "mutations.py")]
    inputs += [group / "mutation-survivors.tsv"]
    digest = sha256()
    for path in inputs:
        digest.update(str(path).encode() + b"\0" + sha256(path.read_bytes()).digest())
    identity = dict(**compiler_guard.identity(), inputs_sha256=digest.hexdigest())
    cache = group / "mutations.json"
    if cache.exists():
        saved = json.loads(cache.read_text())
        if saved["identity"] == identity:
            print("Reusing matching mutation survey", saved["results"], flush=True)
            return saved
    results = {}
    with tempfile.TemporaryDirectory(dir=check.work) as tmp:
        root = Path(tmp) / "graph"
        for path in inputs:
            target = root / path.resolve().relative_to(Path.cwd())
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, target)
        expected = set()
        with (group / "mutation-survivors.tsv").open() as stream:
            for row in csv.reader(stream, delimiter="\t"):
                if row[0] != "file" and row[-1].strip():
                    expected.add(tuple(row[:4]))
        seen = set()
        for unit in [*replay.SOURCES, "plan"]:
            out = check.work / (unit + ".tsv")
            if out.exists():
                out.unlink()
            run = 'if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
            run += "python3 -B controls/oracle/sweep.py " + unit
            args = ["kmutate", f"controls/{unit}.lsrk", "--root", ".", "--jobs", "1",
                    "--max", "1000", "--seed", "1", "--out", str(out), "--run", run]
            result = subprocess.run(args, cwd=root)
            if result.returncode not in (0, 1):
                raise RuntimeError(f"kmutate failed for {unit}")
            with out.open() as stream:
                rows = list(csv.DictReader(stream, delimiter="\t", quoting=csv.QUOTE_NONE))
            if not 0 < len(rows) < 1000:
                raise ValueError(unit)
            refused = 0
            for row in rows:
                key = tuple(row[k] for k in ("file", "line", "was", "became"))
                if row["result"] == "refused":
                    refused += 1
                elif row["result"] == "SURVIVED" and key in expected:
                    seen.add(key)
                else:
                    raise ValueError(row)
            results[unit] = dict(attempted=len(rows), refused=refused, equivalent=len(rows)-refused)
        if seen != expected:
            raise ValueError("unexpected survivor set")
    compiler_guard.verify({k: identity[k] for k in compiler_guard.identity()})
    report = dict(identity=identity, results=results,
                  command="kmutate controls/UNIT.lsrk --root . --jobs 1 --max 1000 --seed 1 "
                          "--out $AT_WORK/UNIT.tsv --run 'python3 -B controls/oracle/sweep.py UNIT'")
    cache.write_text(json.dumps(report, indent=2) + "\n")
    return report
