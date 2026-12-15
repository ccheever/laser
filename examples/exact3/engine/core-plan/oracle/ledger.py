"""Render the lead's CSV using each group's original claim and pinned lengths."""
import csv
import io
import os
from pathlib import Path
import sys


def read(path, delimiter=","):
    with path.open(newline="") as file:
        return list(csv.DictReader(file, delimiter=delimiter))


def render(rust):
    rows = read(Path("coverage.csv"))
    paths = {r["rust_path"]: r for r in rows}
    assert len(rows) == len(paths)
    for group in read(Path("GROUPS.tsv"), "\t"):
        name = group["group"]
        owned = set(group["paths"].split(","))
        ledger = Path(name, "coverage.csv")
        if not ledger.exists():
            continue
        seen = set()
        for record in read(ledger):
            path = record["rust_path"]
            assert path in owned and path not in seen, (ledger, path)
            seen.add(path)
            assert paths[path]["kind"] == record["kind"], (ledger, path)
            locations = []
            for source in record["k_paths"].replace(";", " ").split():
                if not source:
                    continue
                entry = Path(source)
                if not entry.is_relative_to(name):
                    entry = Path(name, entry)
                assert entry.is_file(), (ledger, entry)
                locations.append(entry.as_posix())
            record["k_paths"] = ";".join(locations)
            paths[path].update(record)
    for path, row in paths.items():
        row["rust_lines"] = len((rust / path).read_bytes().splitlines())
    output = io.StringIO()
    writer = csv.DictWriter(output, rows[0].keys(), lineterminator="\n")
    writer.writeheader()
    writer.writerows(rows)
    return output.getvalue()


if __name__ == "__main__":
    text = render(Path(os.environ["RUST_TREE"]))
    path = Path("coverage.csv")
    if sys.argv[1:] == ["--write"]:
        path.write_text(text)
    elif sys.argv[1:]:
        sys.exit("usage: python3 oracle/ledger.py [--write]")
    elif text != path.read_text():
        sys.exit("coverage.csv differs from the pin or group ledgers")
