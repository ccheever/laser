"""Build the separate persistent compiler owner and its direct-import replay."""
import json
import os
from pathlib import Path
import re
import shutil

MODULES = ("shared", "native_result", "context", "prepared", "compile_turn")


def stage(s):
    for name in MODULES:
        src = Path("..") if name == "shared" else Path("../shared")
        shutil.copyfile(src/(name+".lsrk"), s/(name+".lsrk"))


def assemble(s, base, test=False):
    # Owner mode permits schema-only siblings. Keep the executable shared
    # providers private to the archive so the joint ABI cannot define them twice.
    parts = [(s/(name+".lsrk")).read_text() for name in MODULES]
    parts += [Path(name+".lsrk").read_text() for name in ("compiler","handoff","warm_queue","compiler_owner")]
    text = re.sub(r'^from ".*" import .*$', '', "\n".join(parts), flags=re.M)
    text = re.sub(r"^pub fn ", "fn ", text, flags=re.M)
    if test:
        # Only the native mutation harness constrains this arena. Drive
        # both log configurations through a real exhausted reservation.
        text=text.replace("products: Arena[GvWorkersProduct]=arena_new(0)",
                          "products: Arena[GvWorkersProduct]=arena_new(1024)")
        text += Path("oracle/initial.in").read_text()
    path = base/"gvcompiler.lsrk"
    path.write_text(text)
    return [os.environ["LASER"],"build",path,"--owner","GvWorkersCompiler","--lean",
            "--release","--emit-abi",base/"ownerabi","--static-lib",base/"libgvcompiler.a"]


def render():
    cases = [Path("oracle/compiler_tests.lsrk").read_text()]
    lines = Path("oracle/meter-vectors").read_text().splitlines()
    for line in lines:
        n,p,i,beside,nanos,warm,frame = map(int,line.split())
        if p == 0:
            cases.append(f"""
pub fn test_gv_workers_meter_{len(cases)}() -> bool:
	facets fuel
	var m=gv_workers_empty()
	var jobs: Arena[GvPreparedJob]=arena_new(0)
	var log: Arena[GvCompileTurn]=arena_new(0)
	for j in 0..<{n}:
		var warm: u32=0
		if j%3==0: warm=1
		if gv_workers_begin(edit m:, edit jobs:, edit log:, pass: 0, warm:, probe: 1)!=as_u64(j)+1: return false""")
        cases.append(f"\tif not gv_workers_check_call(edit m:, edit jobs:, edit log:, i: {i}, p: {p}, beside: {beside}, nanos: {nanos}, warm: {warm}, frame: {frame}): return false")
        if p+1 == n:
            cases.append("\treturn jobs.len==0")
    return len(lines), "\n".join(cases)+"\n"


def replay(s,run):
    n,tests = render()
    (s/"compiler.tests").write_text(tests)
    path = s/"meter.lsrk"
    src = Path("compiler.lsrk").read_text()+"\n"+tests
    path.write_text(src)
    laser = os.environ["LASER"]
    result = json.loads(run([laser,"test",path,"--json"],"meter.log"))
    assert result["passed"] == tests.count("pub fn test_") and len(result["arms"]) == 3
    return dict(vectors=n,tests=result["passed"],arms=result["arms"])


if __name__ == "__main__":
    import subprocess
    subprocess.run(assemble(Path(os.environ["S"]),Path("."),test=True),check=True)
    subprocess.run(["rustc","--edition=2024","oracle/owner_check.rs","-L","native=.",
                    "-lstatic=gvcompiler","-o","owner_test"],check=True)
    subprocess.run(["./owner_test"],check=True)
