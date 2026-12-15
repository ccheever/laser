"""Check counts and explanations against the current per-file kmutate reports."""
import csv
from pathlib import Path
import sys


def read(path):
    with path.open() as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def key(row):
    return tuple(row[field] for field in ("file", "line", "was", "became"))


group = Path(__file__).resolve().parents[1]
reports = Path(sys.argv[1])
files = (group / "join").read_text().split() + ["oracle/store.lsrk"]
summary = read(group / "mutation-sample.tsv")
assert [r["file"] for r in summary] == files
survivors = []
for entry in summary:
    name = entry["file"]
    rows = read(reports / (Path(name).stem + ".tsv"))
    assert rows and all(r["file"] == name for r in rows)
    survivors.extend(key(r) for r in rows if r["result"] == "SURVIVED")
    totals = (len(rows), sum(r["result"] == "refused" for r in rows),
              sum(r["result"] == "SURVIVED" for r in rows))
    assert totals[0] == sum(totals[1:]), name
    assert totals == tuple(int(entry[k]) for k in ("seeded", "refused", "survived")), (name, totals)
reasons = read(group / "mutation-survivors.tsv")
assert all(r["reason"].strip() for r in reasons)
assert sorted(survivors) == sorted(map(key, reasons)), (survivors, reasons)
for label, rows in [("pages", summary[:-1]), ("projection", summary[-1:])]:
    print(label, *(sum(int(r[k]) for r in rows) for k in ("seeded", "refused", "survived")))
