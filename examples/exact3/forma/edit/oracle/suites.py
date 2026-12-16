"""Compare actual test identities, including cases enabled on this host."""
from collections import Counter
import csv
import json
from pathlib import Path
import re
import check as c


def coverage():
    group = Path("edit")
    with (group / "coverage.csv").open() as f:
        rows = list(csv.DictReader(f))
    paths = Counter()
    for table in Path(".").glob("*/coverage.csv"):
        with table.open() as f:
            paths.update(row["rust_path"] for row in csv.DictReader(f))
    with open("GROUPS.tsv") as f:
        expected = next(r for r in csv.DictReader(f, delimiter="\t") if r["group"] == "edit")
    assert sorted(r["rust_path"] for r in rows) == sorted(expected["paths"].split(","))
    counts = Counter()
    for row in rows:
        source = row["rust_path"]
        assert paths[source] == 1, source
        lines = (c.rust / source).read_bytes().count(b"\n")
        assert lines == int(row["rust_lines"]), source
        assert all((group / item).is_file() for item in row["k_paths"].split())
        if row["kind"] == "test":
            assert row["status"] == "replayed"
        counts[row["kind"]] += lines
    return dict(files=len(rows), lines=dict(counts))


def suites(folder, env=None):
    counts = {}
    def execute(package, key, args):
        # A failing test makes cargo exit nonzero: the gate is the same
        # passing and failing tests, by name, as the stock control's.
        try:
            log = c.cargo(folder, "test", "--no-fail-fast", "-p", package, *args, env=env)
        except RuntimeError as error:
            log = str(error)
        c.write(c.work / f"{folder.name}-{key}.log", log)
        groups = re.findall(r"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; .*? (\d+) filtered out", log)
        assert groups and all(f == "0" for *_, f in groups), log[-4000:]
        passed, failed, ignored = [sum(int(row[k]) for row in groups) for k in (0, 1, 2)]
        names = sorted(re.findall(r"^test (.+?) \.\.\. ok$", log, re.M))
        failing = sorted(re.findall(r"^test (.+?) \.\.\. FAILED$", log, re.M))
        assert len(names) == passed > 0 and len(failing) == failed, (package, passed, len(names), failed, failing)
        stock = c.work / f"stock-{key}.names"
        if folder.name == "stock":
            c.write(stock, json.dumps(dict(passed=names, failed=failing)))
        else:
            assert json.loads(stock.read_text()) == dict(passed=names, failed=failing), key
        if key == "exact-forma":
            cases = [s[7:] for s in Path("edit/oracle/native.txt").read_text().splitlines() if s.startswith("! case ")]
            assert cases and all(names.count(s) == 1 for s in cases), set(cases)-set(names)
            original = (c.rust / "forma/src/edit/batch.rs").read_text()
            current = (folder / "forma/src/edit/batch.rs").read_text()
            anchor = "#[cfg(test)]\nmod tests"
            assert current.split(anchor)[1] == original.split(anchor)[1]
        return dict(passed=passed, ignored=ignored, failed=failed)

    for package in ("exact-forma", "contract-lower"):
        counts[package] = execute(package, package, ["--", "--test-threads=4"])
    c.stage["suites"][folder.name] = counts
    width = execute("contract-lower", "operand-limits",
                    ["--test", "operand_limits", "--", "--ignored", "--test-threads=1"])
    assert not width["ignored"]
    c.stage.setdefault("extra_operand_limits", {})[folder.name] = width["passed"]
    print(folder.name, counts, "and", width["passed"], "full-width operand tests", flush=True)
    return counts
