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
    root=Path(".") if test else Path("owner")
    parts += [(root/(name+".lsrk")).read_text() for name in ("compiler","handoff","warm_queue","compiler_owner")]
    text = re.sub(r'^from ".*" import .*$', '', "\n".join(parts), flags=re.M)
    text = re.sub(r"^pub fn ", "fn ", text, flags=re.M)
    if test:
        text += Path(__file__).with_name("initial.in").read_text()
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
    src = Path("owner/compiler.lsrk").read_text()+"\n"+tests
    path.write_text(src)
    laser = os.environ["LASER"]
    result = json.loads(run([laser,"test",path,"--json"],"meter.log"))
    assert result["passed"] == tests.count("pub fn test_") and len(result["arms"]) == 3
    return dict(vectors=n,tests=result["passed"],arms=result["arms"])


def fast_probe():
    # The symbol prefix includes a hash of this particular mutant. Resolve
    # it from its emitted ABI, including the two appended test methods.
    abi=Path("ownerabi/gvcompiler.rs").read_text()
    prefix=re.search(r'link_name = "(laser_host_\w+_)size"',abi)[1]
    methods={name:name for name in ("size","align","begin","clear","create")}
    for name in ("initial","refusal"):
        body=abi.split("pub fn r#"+name+"(",1)[1].split("\n    }",1)[0]
        methods[name]=re.search(r"unsafe \{ (method\d+)\(",body)[1]
    flags=[f"-Downer_{name}={prefix}{method}" for name,method in methods.items()]
    return ["cc","-std=c11",*flags,"owner_fast.c","libgvcompiler.a","-lm","-o","owner_test"]


if __name__ == "__main__":
    import subprocess
    import sys
    fast=sys.argv[1:]==["fast"]
    args=assemble(Path("."),Path("."),test=True)
    if fast:
        args[args.index("--release")]="--dev"
    subprocess.run(args,check=True)
    probe=fast_probe() if fast else [
        "rustc","--edition=2024","owner_check.rs","-L","native=.",
        "-lstatic=gvcompiler","-o","owner_test"]
    subprocess.run(probe,check=True)
    subprocess.run(["./owner_test"],check=True)
