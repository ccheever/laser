"""Recompute the seeded fault counts and require each surviving edit to be explained."""
from collections import Counter
from pathlib import Path
import csv
import os
import shlex
import subprocess


def read_table(path):
    with path.open() as stream:
        return list(csv.DictReader(stream, delimiter="\t", quoting=csv.QUOTE_NONE))


def identity(row):
    return tuple(row[k] for k in ("file", "line", "was", "became"))


def sweep(src, work, receipt):
    files = sorted(p.relative_to(src) for p in src.glob("*.lsrk"))
    files += sorted(p.relative_to(src) for p in (src/"vendor").rglob("*.lsrk"))
    reasons = read_table(src/"mutation-survivors.tsv")
    assert all(r["reason"].strip() for r in reasons)
    expected = Counter(map(identity, reasons))
    survivors = Counter()
    outputs = work/"faults"
    outputs.mkdir()
    summary = outputs/"mutation-results.tsv"
    env = dict(os.environ, PLAN_SHARED=str(src.parent))
    records = receipt["kmutate"] = []
    with summary.open("w") as stream:
        writer = csv.writer(stream, delimiter="\t", lineterminator="\n")
        writer.writerow(["file", "seeded", "refused", "timeout", "survived"])
        for path in files:
            name = str(path)
            report = outputs/(name.replace("/", "_")+".tsv")
            cmd = ["kmutate", name, "--root", ".", "--seed", "1", "--max", "40",
                   "--jobs", "3", "--timeout", "180", "--run",
                   "python3 oracle/mutate.py "+shlex.quote(name), "--out", str(report)]
            label = shlex.join(cmd).replace(str(work), "$WORK")
            print(label, flush=True)
            proc = subprocess.run(cmd, cwd=src, env=env, stdout=subprocess.PIPE,
                                  stderr=subprocess.STDOUT, text=True)
            report.with_suffix(".log").write_text(proc.stdout)
            record = dict(command=label, cwd="$CODE", PLAN_SHARED="$CODE/..", exit=proc.returncode)
            records.append(record)
            if not report.exists() or proc.returncode not in (0, 1):
                raise RuntimeError(proc.stdout[-1600:])
            rows = read_table(report)
            counts = Counter(r["result"] for r in rows)
            assert all(r["file"] == name for r in rows)
            assert not set(counts) - {"refused", "timeout", "SURVIVED"}
            assert proc.returncode == int(bool(counts["SURVIVED"])), proc.stdout[-1600:]
            survivors.update(identity(r) for r in rows if r["result"] == "SURVIVED")
            record.update(file=name, seeded=len(rows), refused=counts["refused"],
                          timeout=counts["timeout"], survived=counts["SURVIVED"])
            writer.writerow([name, len(rows), counts["refused"], counts["timeout"], counts["SURVIVED"]])
            stream.flush()
    assert survivors == expected, (survivors-expected, expected-survivors)
    assert all(r["timeout"] == 0 for r in records), "timed-out fault"
    assert summary.read_bytes() == (src/"mutation-results.tsv").read_bytes(), summary
