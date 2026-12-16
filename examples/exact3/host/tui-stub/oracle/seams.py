"""Cross-check the shared inventory against the per-group coverage tables."""
import csv
from pathlib import Path
import re

from groups import inventory


def rows(path):
    with open(path) as src:
        return list(csv.DictReader(src, delimiter="\t"))


def check():
    groups, paths = inventory()
    coverage = {}
    for table in Path(".").rglob("coverage.csv"):
        with table.open() as src:
            for row in csv.DictReader(src):
                path = row["rust_path"]
                if path in coverage:
                    assert path in groups["surface"]["paths"].split(","), path
                    assert coverage[path]["rust_lines"] == row["rust_lines"]
                coverage[path] = row
    assert paths == coverage.keys()
    entries = rows("SEAMS.tsv")
    by_name = {}
    last = None
    for row in entries:
        name = row["seam"]
        assert name not in by_name, name
        by_name[name] = row
        assert row["kind"] in {"storage", "map", "object", "payload", "callback"}, name
        assert row["state"] in {"open", "published", "adopted"}, name
        waiting = row["rows waiting"].split(",")
        assert len(set(waiting)) == len(waiting) and set(waiting) <= paths, name
        lines = sum(int(coverage[p]["rust_lines"]) for p in waiting)
        assert lines == int(row["lines waiting"]) and (last is None or lines <= last), name
        last = lines
    notes = Path("LEAD-NOTES.md").read_text().split("## Shared row imports", 1)[1]
    exports = Path("EXPORTS.md").read_text()
    # SecurityPolicy uses two roles of TuiText, with no second layout.
    implementations = {"OwnedText", "SecurityPolicy"}
    assert "TuiText" in exports and "SecurityPolicy" in exports
    for row in rows("shared/catalog.tsv"):
        seam = row["seam"]
        assert seam not in implementations, seam
        implementations.add(seam)
        name = row["module"]
        src = Path("shared", name + ".lsrk").read_text()
        assert "pub record " + row["record"] + ":" in src
        assert row["record"] in exports
        operations = ["create", "find", "edit"]
        if by_name[seam]["kind"] == "callback":
            operations.append("request")
        for op in operations:
            function = f"tui_{name}_{op}"
            assert f"pub fn {function}(" in src and function in exports, function
        waiting = set(by_name[seam]["rows waiting"].split(","))
        for owner, group in groups.items():
            owned = waiting.intersection(group["paths"].split(","))
            if owned:
                section = notes.split("### " + owner + "\n", 1)[1].split("### ", 1)[0]
                line = next(line for line in section.splitlines() if line.startswith(f"| {seam} |"))
                assert name + ".lsrk" in line and all(Path(p).name in line for p in owned), line
    assert implementations == {s for s, row in by_name.items() if row["state"] != "open"}
    for line in Path("NEEDS.md").read_text().splitlines():
        if line.startswith("| ") and re.search(r"\.rs \(\d+\)", line):
            fields = line.strip("|").split("|")
            sizes = re.findall(r"([\w./]+\.rs) \((\d+)\)", fields[-2])
            for name, count in sizes:
                assert coverage["host/tui-stub/src/" + name]["rust_lines"] == count, name
            assert sum(int(size) for _, size in sizes) == int(fields[-1].replace(",", "")), line
    print(len(implementations), "shared interfaces,", len(groups), "groups,", len(paths), "Rust files")


if __name__ == "__main__":
    check()
