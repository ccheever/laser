"""Use the published module order and ledger checks in the lead's driver."""
import csv
import os
import shutil
import tempfile
from pathlib import Path
from contextlib import contextmanager


@contextmanager
def staged_style(work):
    # During the move to group ledgers the twelve storage rows can still
    # be in the aggregate. Project only that exact case in a scratch copy.
    with Path("storage/coverage.csv").open() as stream:
        table = csv.DictReader(stream)
        fields = table.fieldnames
        if list(table):
            yield Path.cwd()
            return
    with Path("GROUPS.tsv").open() as stream:
        groups = list(csv.DictReader(stream, delimiter="\t"))
    assigned = next(row["paths"].split(",") for row in groups if row["group"] == "storage")
    with Path("coverage.csv").open() as stream:
        table = csv.DictReader(stream)
        assert table.fieldnames == fields
        rows = [r for r in table if r["rust_path"] in assigned]
    assert sorted(assigned) == sorted(r["rust_path"] for r in rows)
    print("Using", len(rows), "aggregate storage rows in scratch", flush=True)
    original = Path.cwd()
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        clone = Path(tmp)/"style"
        shutil.copytree(original, clone, ignore=shutil.ignore_patterns(".git", "__pycache__", "target"))
        with (clone/"storage/coverage.csv").open("w", newline="") as stream:
            writer = csv.DictWriter(stream, fields)
            writer.writeheader()
            writer.writerows(rows)
        try:
            os.chdir(clone)
            yield clone
        finally:
            os.chdir(original)


def production(c, work):
    with staged_style(work):
        body = c.production(c.prepare(work, {}, False))
    c.declared(body)
    return body


def imports(c, work):
    """Exercise the published modules through actual sibling calls."""
    import json
    module = work/"imports"
    module.mkdir(parents=True, exist_ok=True)
    selected = ["animation", "arc_ranges"]
    with staged_style(work):
        c.run("python3", "-B", "shared/vendor.py", module/"api.lsrk", *selected)
    for name in selected:
        src = module/(name+"_tests.lsrk")
        shutil.copyfile(Path("shared/oracle")/src.name, src)
        result = json.loads(c.run(c.laser, "test", src, "--json"))
        assert result["ok"] and result["passed"] and result["arms"] == c.arms
        assert len(result["entries"]) == 1 and result["entries"][0]["status"] == "complete"
        wasm = module/(name+".wasm")
        c.run(c.laser, "build", src, "--release", "--lean", "--target=wasm32",
              "-o", wasm, "--json")
        tests = json.loads(c.run("node", "oracle/wasm.mjs", wasm))
        assert len(tests) == result["passed"]
        c.stage.setdefault("imports", {})[name] = dict(tests=tests, arms=c.arms)
        print(name, len(tests), "sibling tests passed", flush=True)
