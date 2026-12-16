"""Replay the checked-in Rust oracle in kmutate's isolated source copy."""
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

def joined(root=Path(".")):
    def source(name):
        text = (root/name).read_text()
        # The published SHA file uses two spaces per level. Normalize
        # only the temporary join, after checking the original bytes.
        text = re.sub(r"(?m)^(?:  )+", lambda m: "\t"*(len(m[0])//2), text)
        return re.sub(r"(?m)^from .*\n", "", text)+"\n"
    return "".join(source(name) for name in (root/"order").read_text().splitlines())

def checked_report(source, output, count, *, mutant=False):
    report=json.loads(output)
    assert report["test_report_version"]==2 and report["entry_errors"]==0
    entry,=report["entries"]
    assert Path(entry["path"])==source and entry["status"]=="complete" and entry["error"] is None
    tests=entry["tests"]
    assert len(tests)==len({t["name"] for t in tests})==count>0
    for status in ("passed","failed"):
        assert report[status]==sum(t["status"]==status for t in tests)
    assert report["passed"]+report["failed"]==count
    assert report["ok"] is (not mutant) and (report["failed"]>0)==mutant
    assert set(report["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    return report

def test_command(laser, source):
    return [laser,"test",source,"--json","--native-timeout-ms","3600000"]

if __name__=="__main__":
    raw=joined()
    tests=Path("oracle/vectors.lsrk").read_text()+"\n"+Path("oracle/private.lsrk").read_text()
    with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as work:
        source=Path(work)/"cases.lsrk"
        source.write_text(raw+tests)
        output=subprocess.check_output(test_command(os.environ["LASER"],source),text=True)
        passed=checked_report(source,output,tests.count("pub fn test_"))
        print(passed["passed"], "cases")
