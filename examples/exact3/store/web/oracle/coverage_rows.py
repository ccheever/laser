"""The crate's coverage is the union of the group tables named in GROUPS.tsv."""
import csv
import os
from pathlib import Path


def groups(root=Path(".")):
    rows = list(csv.DictReader((root / "GROUPS.tsv").read_text().splitlines(), delimiter="\t"))
    return {r["group"]: dict(r, paths=r["paths"].split(","), needs=[] if r["needs"] == "-" else r["needs"].split(","))
            for r in rows}


def coverage_rows(root=Path("."), only=None):
    """Rows of every group (or of `only`), k_paths made relative to the crate root."""
    out = []
    table = groups(root)
    for name, g in table.items():
        if only and name not in only:
            continue
        rows = list(csv.DictReader((root / name / "coverage.csv").read_text().splitlines()))
        assert [r["rust_path"] for r in rows] == g["paths"], name
        for r in rows:
            r = dict(r, group=name)
            r["k_paths"] = " ".join(os.path.normpath(os.path.join(name, p)) for p in r["k_paths"].split())
            out.append(r)
    return out
