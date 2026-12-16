"""Match the pinned package and its writer manifest, excluding nested crates."""
import csv
import hashlib
import os
from pathlib import Path

def coverage_path(name):
    # The original controls slice predates group directories.
    local = Path(name) / "coverage.csv"
    return Path("coverage.csv") if name == "controls" and not local.is_file() else local


def audit():
    root = Path(os.environ["RUST_TREE"])
    tool = root / "apple/tool"
    expected = set()
    for directory, folders, files in os.walk(tool):
        current = Path(directory)
        if current != tool and "Cargo.toml" in files:
            folders.clear()
            continue
        folders[:] = [name for name in folders if name not in {".git", "target"}]
        expected.update((current / name).relative_to(root).as_posix()
                        for name in files if name.endswith(".rs"))
    seen, groups, lead = set(), set(), set()
    lines = 0
    writers = {}
    for row in csv.DictReader(Path("GROUPS.tsv").read_text().splitlines(), delimiter="\t"):
        name = row["group"]
        paths = row["paths"].split(",")
        if name in groups or len(paths) != len(set(paths)) or seen.intersection(paths):
            raise ValueError("duplicate writer or path at " + name)
        if row["needs"] != "-" and not set(row["needs"].split(",")) <= groups:
            raise ValueError("missing or out-of-order prerequisite at " + name)
        writers[name] = set(paths)
        groups.add(name)
        seen.update(paths)
        if row["state"] == "lead":
            lead.update(paths)
        lines += sum(len((root / path).read_bytes().splitlines()) for path in paths)
    if seen != expected:
        raise ValueError(sorted(seen ^ expected))
    for name, owned in writers.items():
        file = coverage_path(name)
        if not file.exists() and not owned.intersection(lead):
            continue
        coverage = list(csv.DictReader(file.read_text().splitlines()))
        if len(owned) != len(coverage) or owned != {r["rust_path"] for r in coverage}:
            raise ValueError("writer coverage does not match manifest for " + name)
        for row in coverage:
            if int(row["rust_lines"]) != len((root / row["rust_path"]).read_bytes().splitlines()):
                raise ValueError(row["rust_path"])
    digest = hashlib.sha256(Path("types.lsrk").read_bytes()).hexdigest()
    if digest not in Path("PLAN.md").read_text():
        raise ValueError("shared layout changed")
    return dict(files=len(seen), lines=lines, groups=len(groups), lead=len(lead), types_sha256=digest)

if __name__ == "__main__":
    print(audit())
