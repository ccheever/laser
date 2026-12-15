"""Check the equality and adjacent inputs of each documented equivalent edit."""
import csv
import json
from pathlib import Path
import sys

sys.path.insert(0, "oracle")
import check as c

sources = {name: Path(name).read_text() for name in Path("SOURCES").read_text().splitlines()}
shared = Path("../shared.lsrk").read_text()
tests = Path("oracle/stock/survivors.lsrk").read_text()
src = c.work / "neighbors.lsrk"


def run(units):
    src.write_text(shared + "".join(units.values()) + tests)
    result = json.loads(c.run(c.laser, "test", src, "--json"))
    assert result["ok"] and result["passed"] == tests.count("pub fn test_gd_")
    assert result["arms"] == ["native-o3", "native-asan-ubsan", "pilot"]
    return result["passed"]


results = {"unchanged": run(sources), "equivalent": []}
with open("mutation-survivors.tsv") as f:
    for row in csv.DictReader(f, delimiter="\t"):
        name = Path(row["file"]).name
        lines = sources[name].splitlines(keepends=True)
        index = int(row["line"]) - 1
        before = lines[index]
        # At lines 76 and 77 seed 1 selected the first (span) comparison.
        lines[index] = before.replace(row["was"], row["became"], 1)
        assert before != lines[index]
        units = dict(sources)
        units[name] = "".join(lines)
        results["equivalent"].append(dict(file=name, line=index+1, changed=lines[index].strip(),
                                          passed=run(units)))
report = c.work / "neighbors.json"
report.write_text(json.dumps(results, indent=2) + "\n")
print("Neighbor evidence", report)
