"""Compile the consumer against exactly the modules staged for other crates."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
from stage_shared import stage

laser = os.environ["LASER"]

def run(*cmd):
    result = subprocess.run(cmd, text=True, stdout=subprocess.PIPE)
    if result.returncode:
        print(result.stdout[:2400], file=sys.stderr)
        result.check_returncode()
    return result.stdout

def consumer(folder, name, full):
    if name == "consumers":
        for path in sorted(Path("oracle/consumers").glob("*/*.lsrk")):
            if path.name == "types.lsrk":
                # Both providers name the type-only sibling types.lsrk.
                with (folder/path.name).open("ab") as out:
                    out.write(b"\n"+path.read_bytes())
            else:
                shutil.copyfile(path, folder/path.name)
    src = folder/(name+".lsrk")
    shutil.copyfile(Path("shared/tests")/src.name, src)
    report = json.loads(run(laser, "test", src, "--json"))
    entry, = report["entries"]
    assert report["test_report_version"] == 2 and report["ok"] and not report["entry_errors"]
    assert entry["path"] == str(src) and entry["status"] == "complete"
    assert report["passed"] == len(entry["tests"]) > 0 and not report["fuel_exhausted"]
    assert all(t["status"] == "passed" for t in entry["tests"])
    if not full:
        return
    wasm = src.with_suffix(".wasm")
    flags = ["--release", "--lean", "--json"]
    native = json.loads(run(laser, "build", src, *flags, "--target=native64", "--emit-abi", folder))
    os.environ.setdefault("LASER_WASM_CC", str(Path("oracle/wasm-cc.sh").resolve()))
    os.environ.setdefault("LA_WASM_CLANG", shutil.which("clang-18") or "clang")
    web = json.loads(run(laser, "build", src, *flags, "--target=wasm32",
                         "-o", wasm))
    assert int(run("node", "oracle/wasm.mjs", wasm)) == report["passed"]
    return dict(tests=report["passed"], arms=report["arms"]+["wasm32"],
                lean={k:dict(approved=i["lean_approved"], residual=i["lean_total"]-i["lean_approved"])
                      for k,i in (("native64",native),("wasm32",web))})

def check(folder, names, full):
    stage(folder)
    results = {name:consumer(folder,name,full) for name in names}
    if full:
        results["sha256"] = {p.name:hashlib.sha256(p.read_bytes()).hexdigest()
                            for p in sorted(folder.glob("*.lsrk"))}
        print(json.dumps(results))
        return results

if __name__=="__main__":
    with tempfile.TemporaryDirectory() as dest:
        names = sys.argv[1:]
        check(Path(dest)/"vendor", names or ["loaded", "request", "exchange", "consumers"], not names)
