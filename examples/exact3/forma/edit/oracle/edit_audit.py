"""Independently mutate the edit modules against the committed replay."""
from collections import Counter
import csv
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

group = Path("edit")
files = (group / "JOIN.txt").read_text().splitlines()
summary = group / "oracle/mutation-audit.json"
table = group / "oracle/mutation-audit.tsv"
# check.sh has already chosen the toolchain; kmutate passes the environment on.
command = "python3 edit/oracle/check_edit.py mutate"
MAX = 40  # kmutate's own default sample per file
JOBS = os.environ.get("FORMA_EDIT_AUDIT_JOBS", "2")


def key(row):
    return tuple(row[k] for k in ("file", "line", "was", "became"))


def read(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def validate(rows):
    counts = {}
    for file in files:
        source = group / file
        lines = source.read_text().splitlines()
        cases = [row for row in rows if row["file"] == str(source)]
        assert 0 < len(cases) <= MAX, file
        for row in cases:
            assert lines[int(row["line"]) - 1].strip() == row["source"].strip(), row
            assert row["result"] in ("refused", "SURVIVED"), row
        counts[file] = Counter(r["result"] for r in cases)
    survived = Counter(key(r) for r in rows if r["result"] == "SURVIVED")
    explained = read(group / "mutation-survivors.tsv")
    reasons = Counter(key(r) for r in explained if r["reason"].strip())
    # Every survivor of this run has a reason. kmutate's sample moves when
    # the replay changes, so a reason may cover a survivor of an earlier
    # sample; it must still name a line that holds what it mutated.
    assert not survived - reasons, survived - reasons
    assert max(reasons.values(), default=1) == 1, reasons
    for r in explained:
        lines = Path(r["file"]).read_text().splitlines()
        assert r["was"] in lines[int(r["line"]) - 1], r
    return counts


def recorded():
    rows = read(table)
    assert validate(rows) == json.loads(summary.read_text())
    return dict(command="./check.sh audit", seeded=len(rows),
                refused=sum(r["result"] == "refused" for r in rows),
                equivalent=sum(r["result"] == "SURVIVED" for r in rows),
                table_sha256=hashlib.sha256(table.read_bytes()).hexdigest())


def main():
    out = Path(os.environ["CARGO_TARGET_DIR"]) / "forma-edit-audit"
    out.mkdir(exist_ok=True, parents=True)
    selected = sys.argv[1:] or files
    for file in selected:
        if file == "collect":
            continue
        assert file in files
        with TemporaryDirectory(dir=out) as directory:
            target = Path(directory) / (file + ".tsv")
            result = subprocess.run(["kmutate", group / file, "--root", ".", "--run", command,
                                     "--max", str(MAX), "--seed", "1", "--jobs", JOBS,
                                     "--timeout", "90", "--out", target])
            assert result.returncode in (0, 1) and target.is_file()
            target.replace(out / target.name)
    rows = []
    for file in files:
        for row in read(out / (file + ".tsv")):
            del row["seconds"]
            rows.append(row)
    counts = validate(rows)
    with table.open("w") as f:
        writer = csv.DictWriter(f, fieldnames=rows[0], delimiter="\t", lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)
    summary.write_text(json.dumps(counts, indent=2) + "\n")
    print(recorded())


if __name__ == "__main__":
    main()
