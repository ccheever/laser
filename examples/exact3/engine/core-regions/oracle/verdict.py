"""Treat invalidated tests and entry errors as infrastructure failures."""
import json
from pathlib import Path
import re

OPTIONS = ["--native-timeout-ms", "3600000", "--json"]


def complete(output, path, reject=False):
    result=json.loads(output)
    assert result["test_report_version"]==2 and result["entry_errors"]==0, output[-1600:]
    entry,=result["entries"]
    assert entry["status"]=="complete" and Path(entry["path"]).resolve()==Path(path).resolve(),entry
    expected=re.findall(r"(?m)^(?:pub )?fn (test_\w+)\(",Path(path).read_text())
    assert expected and sorted(x["name"] for x in entry["tests"])==sorted(expected)
    assert all(t["status"] in {"passed","failed"} for t in entry["tests"])
    assert sum(t["status"]=="failed" for t in entry["tests"])==result["failed"]
    assert result["passed"]+result["failed"]==len(expected)
    assert result["ok"]== (not reject) and bool(result["failed"])==reject
    assert set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    return result
