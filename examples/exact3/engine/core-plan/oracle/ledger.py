"""Check the per-writer coverage files and render one row per pinned path."""
import csv
import io
import os
from pathlib import Path
import sys


def read(path, delimiter=","):
    with path.open(newline="") as file:
        return list(csv.DictReader(file, delimiter=delimiter))


def render(rust):
    rows = read(Path("inventory.tsv"), "\t")
    paths = {r["rust_path"]: r for r in rows}
    assert len(rows) == len(paths)
    for path, row in paths.items():
        assert int(row["rust_lines"]) == len((rust / path).read_bytes().splitlines()), path
    assigned = set()
    claims = set()
    groups = read(Path("GROUPS.tsv"), "\t")
    roots = {"shared", *(g["group"] for g in groups)}
    for group in groups:
        name = group["group"]
        owned = set(group["paths"].split(","))
        assert not assigned.intersection(owned), name
        assigned.update(owned)
        for path in owned:
            paths[path].update(status="untouched", rung="0", k_paths="", notes=name)
        # The original index ledger predates the handoff. A group
        # ledger replaces it atomically, never combining two claims.
        ledger = Path(name, "coverage.csv")
        if name == "index" and not ledger.exists():
            ledger = Path("coverage.csv")
        if not ledger.exists():
            assert not Path(name).is_dir(), f"missing {ledger}"
            continue
        claims.add(ledger)
        seen = set()
        for record in read(ledger):
            path = record["rust_path"]
            assert path in owned and path not in seen, (ledger, path)
            seen.add(path)
            for field in ("kind", "rust_lines"):
                assert paths[path][field] == record[field], (ledger, path, field)
            locations = []
            for source in record["k_paths"].replace(";", " ").split():
                entry = Path(source)
                assert not entry.is_absolute(), (ledger, entry)
                # Cross-group calls can credit published providers by
                # their crate-relative path. Bare paths belong to the writer.
                if entry.parts[0] not in roots:
                    entry = Path(name, entry)
                entry = entry.resolve().relative_to(Path.cwd())
                assert entry.is_file(), (ledger, entry)
                locations.append(entry.as_posix())
            record["k_paths"] = ";".join(locations)
            paths[path].update(record)
        if name == "index":
            assert seen == owned, (ledger, owned - seen)
    assert assigned == paths.keys()
    expected = set(Path(".").glob("*/coverage.csv"))
    if Path("index/coverage.csv") not in expected:
        expected.add(Path("coverage.csv"))
    assert claims == expected
    output = io.StringIO()
    writer = csv.DictWriter(output, rows[0].keys(), lineterminator="\n")
    writer.writeheader()
    writer.writerows(rows)
    return output.getvalue()


if __name__ == "__main__":
    text = render(Path(os.environ["RUST_TREE"]))
    if sys.argv[1:] == ["--all"]:
        sys.stdout.write(text)
    elif sys.argv[1:]:
        sys.exit("usage: python3 oracle/ledger.py [--all]")
