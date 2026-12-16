"""Check the retained observations and match survivors to explanations."""
import csv
import json
import sys
from pathlib import Path


def rows(path):
    with path.open() as stream:
        return list(csv.DictReader(stream, delimiter="\t"))


def counts(directory):
    reasons = {(r["file"], r["line"], r["mutation"])
               for r in rows(Path("mutation-survivors.tsv")) if r["reason"]}
    files = set(Path(".").glob("*.lsrk")) - {Path("types.lsrk")}
    totals = {}
    for path in sorted(files):
        report = directory / (path.stem + ".tsv")
        if path.stem == "coordinate_one" and not report.exists():
            report = directory / "coordinate.tsv"
        data = rows(report)
        assert len(data) == 40, report
        lines = path.read_text().splitlines()
        refused = 0
        for row in data:
            assert row["file"] == path.name
            assert row["source"].strip() == lines[int(row["line"])-1].strip(), row
            if row["result"] == "refused":
                refused += 1
            else:
                assert row["result"] == "SURVIVED", row
                key = (path.name, row["line"], row["was"] + " to " + row["became"])
                assert key in reasons, row
                reasons.remove(key)
        totals[path.name] = dict(seeded=len(data), refused=refused, explained=len(data)-refused)
    assert not reasons, reasons
    return totals


if __name__ == "__main__":
    print(json.dumps(counts(Path(sys.argv[1])), indent=2))
