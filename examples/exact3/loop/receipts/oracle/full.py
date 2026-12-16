"""Confirm surviving named-control mutations on all three native test arms."""
from pathlib import Path
import json, os, subprocess
from join import joined

tests=Path("tests.in").read_text()
Path("native.lsrk").write_text(joined()+tests)
result=json.loads(subprocess.check_output([os.environ["LASER"],"test","native.lsrk","--native-timeout-ms","3600000","--json"]))
entry,=result["entries"]
assert result["ok"] and entry["status"]=="complete" and result["entry_errors"]==0
assert result["passed"]==tests.count("pub fn test_lo_receipts_") and len(result["arms"])==3
