"""Every accepted change must have a file, line, edit and explanation."""
import collections
import csv
import os
from pathlib import Path

root = Path(os.environ["S"]) / "km"
files = sorted(root.glob("*.tsv"))
assert len(files) == 14, files
actual = collections.Counter()
for path in files:
    with path.open() as fd:
        rows = list(csv.DictReader(fd, delimiter="\t", quoting=csv.QUOTE_NONE))
    assert len(rows) == 40
    for row in rows:
        assert row["result"] in {"refused", "SURVIVED"}
        if row["result"] == "SURVIVED":
            actual[tuple(row[k] for k in ("file", "line", "was", "became"))] += 1
with Path("mutation-survivors.tsv").open() as fd:
    expected = collections.Counter()
    for row in csv.DictReader(fd, delimiter="\t", quoting=csv.QUOTE_NONE):
        assert row["reason"].strip()
        expected[tuple(row[k] for k in ("file", "line", "was", "became"))] += 1
assert actual == expected, (actual - expected, expected - actual)
print(40 * len(files), "mutations,", sum(actual.values()), "explained survivors")
