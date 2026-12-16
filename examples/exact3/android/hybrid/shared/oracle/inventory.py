"""Cross-check each waiting row and its published provider at the Exact3 pin."""
import csv
from collections import Counter
import os
from pathlib import Path
import re


def check(root):
    source = Path(os.environ["RUST_TREE"])
    with (root / "GROUPS.tsv").open() as fp:
        groups = list(csv.DictReader(fp, delimiter="\t"))
    owner = {p: g["group"] for g in groups for p in g["paths"].split(",")}
    sizes = {p: len((source / p).read_bytes().splitlines()) for p in owner}
    index = (root / "shared/README.md").read_text()
    links = re.findall(r"^\| `([^`]+)` \| (.+?) \| \[`\.\./shared/([\w.]+)`\]\(\3\) \|$", index, re.M)

    with (root / "SEAMS.tsv").open() as fp:
        rows = list(csv.DictReader(fp, delimiter="\t"))
    assert rows and len({r["seam"] for r in rows}) == len(rows)
    previous = sum(sizes.values())
    waiting = set()
    assert len(rows) == len(links)
    for row, (name, readers, module) in zip(rows, links):
        assert name == row["seam"], row
        paths = row["rows waiting"].split(",")
        assert len(set(paths)) == len(paths), row
        assert sorted({owner[p] for p in paths}) == readers.split(", "), name
        lines = sum(sizes[p] for p in paths)
        assert lines == int(row["lines waiting"]) <= previous, row
        previous = lines
        assert (root / "shared" / module).is_file(), module
        waiting.update(paths)
    return dict(count=len(rows), states=dict(Counter(r["state"] for r in rows)),
                distinct_paths=len(waiting), distinct_lines=sum(sizes[p] for p in waiting))
