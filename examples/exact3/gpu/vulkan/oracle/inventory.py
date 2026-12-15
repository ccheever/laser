"""Check source ownership, coverage and the frozen schema against this checkout."""
import csv
import hashlib
import os
from pathlib import Path
import re


def inventory():
    rust = Path(os.environ["RUST_TREE"]).resolve()
    source = {str(p.relative_to(rust)): len(p.read_bytes().splitlines())
              for p in (rust/"gpu/vulkan").rglob("*.rs") if "target" not in p.relative_to(rust).parts}
    with Path("GROUPS.tsv").open() as file:
        groups = list(csv.DictReader(file,delimiter="\t"))
    seen = set()
    counts = {}
    for row in groups:
        name = row["group"]
        assert re.fullmatch(r"[a-z][a-z0-9_]*",name) and name not in counts
        assert row["ready"] in ("yes","no") and row["state"] in ("lead","open","done")
        assert row["needs"]=="-" or set(row["needs"].split(","))<=counts.keys()
        paths = row["paths"].split(",")
        assert not seen.intersection(paths) and len(paths)==len(set(paths))
        seen.update(paths)
        lines = sum(source[p] for p in paths)
        assert 800<=lines<=6000
        counts[name] = dict(files=len(paths),lines=lines)
    assert seen==set(source) and len(source)==120 and sum(source.values())==48021
    with Path("coverage.csv").open() as file:
        coverage = list(csv.DictReader(file))
    lead = set(groups[0]["paths"].split(","))
    assert len(coverage)==len(lead) and {r["rust_path"] for r in coverage}==lead
    for row in coverage:
        assert int(row["rust_lines"])==source[row["rust_path"]]
        assert all(Path(k).is_file() for k in row["k_paths"].split())
    pins = {}
    for filename in ("shared.lsrk","core/join.txt","oracle/vectors","vendor/base/005/radix.lsrk",
                     "vendor/device/table.lsrk",*sorted(Path("core").glob("*.lsrk"))):
        pins[str(filename)] = hashlib.sha256(Path(filename).read_bytes()).hexdigest()
    return dict(files=len(source),lines=sum(source.values()),groups=counts,sha256=pins)
