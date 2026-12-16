"""Run a portable test consumer in scratch, never an ignored Android test."""
from pathlib import Path
import csv
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

root = Path(__file__).resolve().parent
names = {"assistive": "assistive_tree", "paint": "inactive_route_paint_through"}
laser = os.environ["LASER"]


def command(cmd, work, **env):
    p = subprocess.run(cmd, cwd=work, env=dict(os.environ, **env), text=True,
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if p.returncode:
        print(p.stdout, flush=True)
        raise SystemExit(p.returncode)
    return p.stdout


def check(name, count):
    work = Path(os.environ["TMPDIR"]) / ("probe-" + name)
    work.mkdir(exist_ok=True)
    (work / "abi").mkdir(exist_ok=True)
    import fast
    tests = fast.fixed(name, work)
    result = command([laser,"test","fixed.lsrk","--pilot-fuel","200000000"], work)
    assert f"{tests}/{tests} passed" in result and "Native -O3 == ASan/UBSan == Pilot" in result, result
    files = ["assistive"] if name == "assistive" else ["assistive", "paint"]
    src = "\n".join((root / (f+".lsrk")).read_text() for f in files)
    (work / (name+".lsrk")).write_text(src)
    out = command([laser,"build",name+".lsrk","--release","--lean","--static-lib",
                   "libprobe.a","--emit-abi","abi"], work)
    lean = re.search(r"(\d+/\d+) CheckIr sites approved", out)[1]
    tree = Path(os.environ["RUST_TREE"]) / "android/hybrid"
    stock = (tree / "tests" / ("defect_"+names[name]+".rs")).read_text()
    test = stock + "\n" + (root / "common.rs").read_text() + (root / (name+".rs")).read_text()
    if name == "assistive":
        # Run a second copy of the host case with each parser call compared.
        case = stock[stock.index("#[test]\nfn event_filter_drops"):]
        test += "\n" + case.replace("fn event_filter_drops", "fn compared_filter_drops").replace(
            "filter_pkg_event_line(", "check_filter(").replace("parse_uiautomator_xml(", "check_xml(")
    (work / "compare.rs").write_text(test)
    command(["rustc","--edition=2021","--test","-O","compare.rs","-L",".","-lstatic=probe",
             "-o","compare"], work, CARGO_MANIFEST_DIR=str(tree))
    passed = command(["./compare","--test-threads=1"],work,AH_COUNT=str(count))
    print(passed,flush=True)
    assert "test generated ... ok" in passed and "1 ignored" in passed
    return dict(fixed_tests=tests, arms=3, wasm_tests=tests, native_lean=lean, comparisons_per_entry=count,
                host_tests=int(re.search(r"(\d+) passed",passed)[1]))


if __name__ == "__main__":
    print(check(sys.argv[1], int(sys.argv[2])))
