"""Validate the complete Laser v2 entry, including deliberate negative runs."""
from collections import Counter
from pathlib import Path
import json, re

args = ("--json", "--native-timeout-ms", "3600000")

def report(path, raw, negative=False):
    data = json.loads(raw)
    assert data["test_report_version"] == 2 and data["entry_errors"] == 0
    entry, = data["entries"]
    assert Path(entry["path"]).resolve() == path.resolve()
    assert entry["status"] == "complete" and entry["error"] is None, entry
    names = re.findall(r"^(?:pub )?fn (test_\w+)\(", path.read_text(), re.M)
    assert names and Counter(names) == Counter(t["name"] for t in entry["tests"])
    counts = Counter(t["status"] for t in entry["tests"])
    assert set(counts) <= {"passed","failed"}, counts
    assert data["ok"] is (not negative) and bool(counts["failed"]) == negative
    assert all(data[k] == counts[k] for k in ("passed","failed"))
    assert set(data["arms"]) == {"native-o3","native-asan-ubsan","pilot"}
    return data
