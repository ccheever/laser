"""Refuse incomplete runs and every unexplained mutation survivor."""
import csv
from pathlib import Path
import sys


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


def key(row):
    return tuple(row[k] for k in ("file", "line", "was", "became"))


def audit(path):
    name = path.with_suffix(".lsrk").name
    source = Path(name).read_text().splitlines()
    faults = rows(path)
    assert len(faults) == 40, path
    for row in faults:
        assert row["file"] == name and row["result"] in ("refused", "SURVIVED"), row
        assert source[int(row["line"])-1].strip() == row["source"], row
    survived = [key(r) for r in faults if r["result"] == "SURVIVED"]
    known = [key(r) for r in rows(Path("mutation-survivors.tsv")) if r["file"] == name]
    assert sorted(survived) == sorted(known), (survived, known)
    print(f"{name}  {len(faults)-len(survived)} refused, {len(survived)} equivalent")
    return len(faults)-len(survived)


if __name__ == "__main__":
    for arg in sys.argv[1:]:
        audit(Path(arg))
