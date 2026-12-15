"""Run the shared interfaces as actual sibling modules, including on Wasm."""
import hashlib
import json
from pathlib import Path
import re
import shutil
import sys
from workspace import HERE, LASER, OUT, run


def paths():
    return [Path("shared", p) for p in Path("shared/SOURCES").read_text().splitlines()]


def check(name, mutation=False):
    work = OUT / ("borrow-" + name)
    work.mkdir(exist_ok=True)
    root = "test_" + name
    files = [Path("shared.lsrk"), Path("shared", name+".lsrk"), Path("shared", root+".lsrk")]
    for path in files:
        shutil.copyfile(path, work / path.name)
    result = dict(sha256={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in files})
    cmd = [LASER, "build", root+".lsrk", "--release", "--lean", "--json"]
    exports = re.findall(r"@export_abi\nfn (fx_\w+)\(", files[-1].read_text())
    assert exports
    for target in (["wasm32"] if mutation else ["wasm32", "native64"]):
        args = ["--wasm-export", "laser_"+exports[0]]
        for export in exports[1:]:
            args.extend(["--wasm-export", "laser_"+export])
        if target=="native64":
            args = ["--emit-abi", "."]
        data = json.loads(run(*cmd, "--target="+target, *args, cwd=work).stdout)
        assert data["ok"] and data["verification_mode"]=="lean4"
        if target=="wasm32":
            run("node", HERE/"shared"/(name+".mjs"), cwd=work)
        else:
            assert data["modules"]==len(files)
            run("clang", "-O3", "-std=c11", "-ffp-contract=off", "-I.",
                *(p.stem+".c" for p in files), HERE/"shared"/(name+".c"), "-o", "probe", cwd=work)
            run("./probe", cwd=work)
            t = json.loads(run(LASER, "test", root+".lsrk", "--json", cwd=work).stdout)
            assert t["ok"] and t["passed"] and t["arms"]==["native-o3","native-asan-ubsan","pilot"]
            result["tests"] = t["passed"]
        result[target] = dict(approved=data["lean_approved"], total=data["lean_total"], exports=exports)
    print("checked", name, result, flush=True)
    return result


if __name__=="__main__":
    check(sys.argv[1], "--mutant" in sys.argv)
