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
        reader = csv.DictReader(file, delimiter="\t", quoting=csv.QUOTE_NONE)
        assert reader.fieldnames == ["group", "paths", "needs", "ready", "state"]
        groups = list(reader)
        assert all(None not in row and all(v and not re.search(r"\s", v) for v in row.values())
                   for row in groups)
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
    for filename in ("shared.lsrk","core/join.txt","oracle/vectors","vendor/base/006/radix.lsrk",
                     "vendor/device/table.lsrk",*sorted(Path("core").glob("*.lsrk"))):
        pins[str(filename)] = hashlib.sha256(Path(filename).read_bytes()).hexdigest()
    return dict(files=len(source),lines=sum(source.values()),groups=counts,sha256=pins)


def combined_coverage(groups, checks):
    """Reconcile group-local claims without inventing rows for missing groups."""
    rust = Path(os.environ["RUST_TREE"])
    by_rung = {}
    by_status = {}
    failures = []

    def add(table, key, lines):
        count = table.setdefault(key, dict(files=0, lines=0))
        count["files"] += 1
        count["lines"] += lines

    for group in groups:
        name = group["group"]
        expected = group["paths"].split(",")
        path = Path("coverage.csv") if name=="core" else Path(name,"coverage.csv")
        rows = {}
        if checks[name]!="not landed":
            if not path.is_file():
                failures.append(f"{path} unavailable")
            else:
                with path.open() as f:
                    for row in csv.DictReader(f):
                        key = row["rust_path"]
                        if key not in expected or key in rows:
                            failures.append(f"{path} unexpected or repeated {key}")
                        rows[key] = row
                if set(rows)!=set(expected):
                    failures.append(f"{path} missing {sorted(set(expected)-set(rows))}")
        for key in expected:
            length = len((rust/key).read_bytes().splitlines())
            row = rows.get(key)
            if row:
                rung = int(row["rung"])
                status = row["status"]
                if int(row["rust_lines"])!=length or rung not in range(5):
                    failures.append(f"{path} invalid line count or rung for {key}")
                if status not in ("complete","replayed","partial","adapter","untouched"):
                    failures.append(f"{path} invalid status for {key}")
                if status=="untouched" and rung:
                    failures.append(f"{path} untouched file with a positive rung for {key}")
            else:
                rung, status = 0, "not landed"
            add(by_rung,str(rung),length)
            add(by_status,status,length)
    if failures:
        raise ValueError("\n".join(failures))
    assert sum(c["files"] for c in by_rung.values())==120
    assert sum(c["lines"] for c in by_rung.values())==48021
    return dict(by_rung=by_rung,by_status=by_status)


def check_base():
    """Match direct dependencies and peers' nested copies against published snapshots."""
    snapshots = sorted(p for p in Path("../../base/snapshot").glob("[0-9][0-9][0-9]") if p.is_dir())
    if not snapshots:
        raise ValueError("missing published base snapshots")
    for path in sorted(Path("vendor").rglob("*.lsrk")):
        if "base" not in path.parts:
            continue
        index = path.parts.index("base")
        version = path.parts[index+1]
        suffix = Path(*path.parts[index+2:])
        matches = [p.name for p in snapshots if (p/suffix).is_file() and (p/suffix).read_bytes()==path.read_bytes()]
        print(path, "matches base", ", ".join(matches) or "none", flush=True)
        if version not in matches:
            raise ValueError(f"{path} differs from its published snapshot")
        if index == 1 and snapshots[-1].name not in matches:
            raise ValueError(f"{path} must be refreshed to base {snapshots[-1].name}")


if __name__ == "__main__":
    check_base()
