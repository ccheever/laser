"""Compile the vendored module and NT vectors as siblings, including negative controls."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile


def test(source, refused=None):
    with tempfile.TemporaryDirectory() as work:
        root = Path(work).resolve()
        (root / "fs_nt.lsrk").write_text(source)
        client = root / "nt_tests.lsrk"
        shutil.copy("oracle/nt_tests.lsrk", client)
        p = subprocess.run([os.environ["LASER"], "test", client, "--json",
                            "--native-timeout-ms", "3600000"], stdout=subprocess.PIPE)
        r = json.loads(p.stdout)
        entry, = r["entries"]
        assert entry["status"] == "complete" and Path(entry["path"]) == client, entry
        assert r["test_report_version"] == 2 and r["fuel_exhausted"] == 0
        assert set(r["arms"]) == {"native-o3", "native-asan-ubsan", "pilot"}
        if refused:
            assert p.returncode and not r["ok"] and r["failed"] > 0, r
            assert any(t["name"] == "test_fs_nt_"+refused and t["status"] == "failed"
                       for t in entry["tests"]), r
        else:
            assert not p.returncode and r["ok"], r
            assert r["passed"] == len(entry["tests"]) > 0
            assert all(t["status"] == "passed" for t in entry["tests"])
            print(r["passed"], "imported NT tests passed")


source = Path("shared/fs_nt.lsrk").read_text()
test(source)
if sys.argv[1:] == ["--negative"]:
    edits = [
        ("j.options=0x200020", "j.options=0x20", "walk"),
        ("j.ticket!=r.ticket", "false", "identity"),
        ("(r.attributes&1024)!=0: j.status=4\n\t\telse if (j.options", "false: j.status=4\n\t\telse if (j.options", "cleanup"),
        ("if j.child!=0: return fs_nt_next", "if false: return fs_nt_next", "cleanup"),
        ("j.result=0\n\treturn result", "j.result=result\n\treturn result", "walk"),
        ("j.error==2 or j.error==3", "j.error==2", "refusal"),
    ]
    for before, after, name in edits:
        assert source.count(before) == 1
        test(source.replace(before, after), name)
    print(len(edits), "targeted NT mutations rejected")
