"""Check ownership against the pinned tree, using newline counts."""
import csv
import hashlib
from pathlib import Path
import re


def check(game):
    frozen = hashlib.sha256(Path("types.lsrk").read_bytes()).hexdigest()
    assert frozen in Path("PLAN.md").read_text()
    assigned = set()
    groups = {}
    table=csv.DictReader(Path("GROUPS.tsv").open(), delimiter="\t")
    assert table.fieldnames==["group","paths","needs","ready","state"]
    for row in table:
        assert row["ready"] in ("yes","no") and row["state"] in ("lead","open","done")
        assert None not in row and " " not in row["paths"]
        group = row["group"]
        assert group not in groups and re.fullmatch("[a-z0-9_]+",group)
        if row["needs"] != "-":
            assert set(row["needs"].split(",")) <= groups.keys()
        paths = row["paths"].split(",")
        assert len(set(paths)) == len(paths) and assigned.isdisjoint(paths)
        groups[group] = set(paths)
        assigned.update(paths)
    files = {str(p.relative_to(game.parent)): p.read_bytes().count(b"\n")
             for p in (game/"physics/3d").rglob("*.rs")}
    assert assigned == files.keys()
    covered = set()
    for group,paths in groups.items():
        table = Path("coverage.csv") if group=="rotation" else Path(group)/"coverage.csv"
        if not table.is_file():
            continue
        for item in csv.DictReader(table.open()):
            path = item["rust_path"]
            assert path in paths and path not in covered, path
            assert int(item["rust_lines"]) == files[path], path
            covered.add(path)
    assert groups["rotation"] <= covered
    return dict(groups=len(groups),files=len(files),lines=sum(files.values()),
                rotation=len(groups["rotation"]),types_sha256=frozen)
