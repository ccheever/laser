"""Check the published inventory against the Rust pin and report distinct waiting rows."""
import csv
import os
from pathlib import Path
import re

cli = Path(__file__).resolve().parents[1]
rust = Path(os.environ.get("RUST_TREE") or Path(os.environ["LANE_ROOT"]) / "rust")
with (cli / "SEAMS.tsv").open() as stream:
    seams = list(csv.DictReader(stream, delimiter="\t"))
states = ("open", "published", "adopted")
groups = {}
for path in cli.glob("*/coverage.csv"):
    with path.open() as stream:
        groups.update((row["rust_path"], row["status"]) for row in csv.DictReader(stream))


def size(path):
    # The CLI assignment includes the final empty segment. Both consumers
    # use physical line counts in their own ledgers.
    text = (rust / path).read_bytes()
    if path.startswith("contract/cli/"):
        return text.count(b"\n") + 1
    return len(text.splitlines())


names = set()
sizes = {}
previous = None
for seam in seams:
    name = seam["seam"]
    paths = seam["rows waiting"].split(",")
    count = int(seam["lines waiting"])
    assert name and name not in names and len(paths) == len(set(paths)), name
    assert seam["state"] in states, name
    assert previous is None or count <= previous, name
    for path in paths:
        if path not in sizes:
            sizes[path] = size(path)
    assert count == sum(sizes[p] for p in paths), name
    names.add(name)
    previous = count

for state in (*states, "all"):
    entries = [row for row in seams if state == "all" or row["state"] == state]
    paths = {p for row in entries for p in row["rows waiting"].split(",")}
    print(state, len(entries), "seams")
    for label, selection in (
        ("CLI", paths.intersection(groups)),
        ("still partial", {p for p in paths if groups.get(p) == "partial"}),
        ("other crates", paths.difference(groups)),
    ):
        print(" ", label, len(selection), "rows", sum(sizes[p] for p in selection), "lines")

exports = (cli / "EXPORTS.md").read_text()
public = set()
for module in (cli / "shared").glob("*.lsrk"):
    if module.stem.endswith("_test"):
        continue
    for name in re.findall(r"^pub (?:record|fn) (\w+)", module.read_text(), re.M):
        assert re.search(r"\b" + name + r"\b", exports), (module.name, name)
        public.add(name)
print(len(public), "documented public records and functions")
