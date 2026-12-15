"""Regenerate the stock inputs and run K with checked, reproducible oracles."""
import hashlib
import json
import os
from pathlib import Path
import platform
import struct
import subprocess
import sys

tmp = Path(os.environ['TMPDIR'])
pins = Path(os.environ['KPORT'])
laser = os.environ['LASER']
evidence = Path("evidence.json")
commands = []
def run(*args, cwd=None, fail=False):
    args = list(map(str, args))
    label = " ".join(args).replace(laser, "laser").replace(str(tmp), "$TMPDIR")
    commands.append(label)
    res = subprocess.run(args, cwd=cwd, capture_output=True, text=True)
    print(label, res.returncode)
    if bool(res.returncode) != fail:
        print(res.stdout[-2000:], res.stderr[-2000:])
        raise RuntimeError(label)
    return res.stdout

def source(files):
    return ''.join(line for name in files for line in Path(name).read_text().splitlines(True)
                   if not line.startswith('from "'))

def main():
    evidence.unlink(missing_ok=True)
    run("python3", "oracle/workspace.py", "reference")
    run("cargo", "build", "--offline", "--locked", "--release", "-p", "exact-layout-block",
        "-p", "exact-layout", cwd=tmp / "reference")
    run("python3", "oracle/harvest.py")
    vectors = (tmp / "vectors.txt").read_bytes()
    assert vectors == Path("oracle/vectors.txt").read_bytes()
    data = [struct.pack("<12i", *map(int, row.split()[1:]))
            for row in vectors.splitlines() if row.startswith(b"query ")]
    assert len(data) == 865
    library = source(["vendor/layout/unit/types.lsrk", "vendor/layout/unit/lib.lsrk",
                      "shared.lsrk", "bands/edges.lsrk", "bands/project.lsrk"])
    code = library + Path("oracle/replay.lsrk").read_text()
    for i in range(0, len(data), 100):
        lit = ''.join(f'\\x{b:02x}' for b in b''.join(data[i:i+100]))
        code += f'pub fn test_lb_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn lb_replay(b"{lit}")\n'
    replay = tmp / "replay.lsrk"
    replay.write_text(code)
    tests = json.loads(run(laser, "test", replay, "--json"))
    print(tests)
    assert tests['passed'] == 9 and tests['failed'] == 0
    mutations = {}
    for old, new in [("left<0", "left>0"), ("right>width", "right<width"),
                     ("direction==0", "direction==1"), ("b: top)>=", "b: top)<")]:
        assert code.count(old)==1
        mutant = tmp / "mutant.lsrk"
        mutant.write_text(code.replace(old, new))
        result = json.loads(run(laser, "test", mutant, "--json", fail=True))
        assert result["failed"] > 0
        mutations[old] = result["failed"]
    lib = tmp / "library.lsrk"
    lib.write_text(library)
    builds = {}
    for target in ["native64", "wasm32"]:
        output = ["--emit-abi", tmp / "abi"] if target == "native64" else ["-o", tmp / "library.wasm"]
        record = json.loads(run(laser, "build", lib, "--release", "--lean", "--target="+target,
                                *output, "--json"))
        print(record)
        builds[target] = {k: record[k] for k in ("lean_approved", "lean_total", "checks_emitted")}
    report = dict(exact3=(pins / "exact3-pin").read_text().strip(),
                  compiler=(pins / "compiler-pin").read_text().strip(), host=platform.platform(),
                  commands=commands, rung1=builds,
                  rung2=dict(queries=len(data), tests=tests, mutations=mutations,
                             digest=hashlib.sha256(vectors).hexdigest()),
                  scope="bands.rs projection only", rung3=None)
    evidence.write_text(json.dumps(report, indent=2)+"\n")

if __name__ == "__main__":
    main()
