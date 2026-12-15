"""Audit K against the group's committed vector data, one source per copy."""
import csv
import json
import os
import subprocess
import sys
from collections import Counter
from pathlib import Path
from tempfile import TemporaryDirectory

group = Path(sys.argv[1])
out = Path(os.environ["CARGO_TARGET_DIR"]) / ("forma-audit-" + group.name)
out.mkdir(exist_ok=True, parents=True)
cmd = ('if [ -n "${LANE_ROOT:-}" ] && [ -f "$LANE_ROOT/lane-env.sh" ]; '
       'then . "$LANE_ROOT/lane-env.sh"; fi; python3 oracle/group.py ' + group.name + ' mutate')
modules = {p.stem: p for p in sorted(group.glob("*.lsrk"))}
subset = set(sys.argv[2:]) or set(modules)
if subset == {"collect"}:
    subset = set()
assert subset <= modules.keys(), subset - modules.keys()

# Publish only a completed campaign. A selective rerun must not delete
# the previous sample while another command is still reading it.
for name, path in modules.items():
    if name not in subset:
        continue
    with TemporaryDirectory(dir=out) as directory:
        table = Path(directory) / (name + ".tsv")
        rc = subprocess.run(["kmutate", path, "--root", ".", "--run", cmd, "--seed", "1",
                             "--max", "40", "--timeout", "45", "--jobs", "1", "--out", table]).returncode
        assert rc in (0, 1) and table.is_file(), path
        table.replace(out / table.name)

rows = []
counts = {}
for name, path in modules.items():
    if subset and name not in subset:
        continue
    with (out / (name + ".tsv")).open() as stream:
        cases = list(csv.DictReader(stream, delimiter="\t"))
    assert 0 < len(cases) <= 40
    lines = path.read_text().splitlines()
    for row in cases:
        assert row["file"] == str(path)
        assert lines[int(row["line"])-1].strip() == row["source"].strip()
        assert row["result"] in ("refused", "SURVIVED"), row
        del row["seconds"]
    counts[str(path)] = dict(Counter(r["result"] for r in cases))
    rows.extend(cases)
print(counts, flush=True)


def key(row):
    return tuple(row[x] for x in ("file", "line", "was", "became"))


actual = Counter(key(r) for r in rows if r["result"] != "refused")
why = group / "mutation-survivors.tsv"
expected = Counter()
if why.exists():
    with why.open() as stream:
        expected.update(key(r) for r in csv.DictReader(stream, delimiter="\t")
                        if r["reason"].strip() and r["file"] in counts)
assert actual == expected, (actual - expected, expected - actual)
if len(counts) == len(modules):
    with open(group / "oracle/mutation-audit.tsv", "w") as f:
        writer = csv.DictWriter(f, fieldnames=rows[0], delimiter="\t", lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)
    (group / "oracle/mutation-audit.json").write_text(json.dumps(counts, indent=2) + "\n")
