"""Run kmutate only on the mesh files changed by this lane."""
from pathlib import Path
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
sys.path.insert(0,"oracle")
from check import build, evidence, laser, run, wasm_linker
from exchange import joined
from contacts import checks

paths=[Path("mesh/access.lsrk"),*sorted(Path("mesh/exchange").glob("*.lsrk"))]


def directory_suite():
    # Exercise private publication failures and the shared visitor state.
    lines=["@export_abi","pub fn p3_mt_audit() -> u32:","\tfacets fuel",
           "\tif not test_p3_mesh_loans(): return 1",
           "\tif not test_p3_mesh_invalid_views(): return 2",
           "\tif not test_p3_mesh_visitors(): return 3",
           "\treturn 0"]
    return "\n".join(lines)+"\n"


def prepare(path):
    if path.stem=="access":
        from check_mesh import wasm, library
        wasm(library(extra=Path("mesh/oracle/features.lsrk").read_text(),groups=("mesh",)),False)
        return
    probe=checks()
    code=joined(probe)+"\n"+probe+"\n"+directory_suite()
    # Drop uncalled routines for this focused check, retaining declarations.
    roots={"p3_mt_audit","test_p3_mesh_visitors"}
    if path.stem!="directory":
        roots.add("p3_probe_geometry")
    code=code.replace("@export_abi\n","")
    pattern=r"(?m)^(?:pub )?fn (\w+)\(.*\n(?:\t.*\n|\n)*"
    bodies={m[1]:m[0] for m in re.finditer(pattern,code)}
    while added:=set(re.findall(r"\b\w+\b","".join(bodies[f] for f in roots)))&bodies.keys()-roots:
        roots.update(added)
    def keep(m):
        if m[1] not in roots:return ""
        return ("@export_abi\n" if m[1] in ("p3_mt_audit","p3_probe_geometry") else "")+m[0]
    code=re.sub(pattern,keep,code)
    (build/"fault.lsrk").write_text(code)
    run(laser,"build","fault.lsrk","--dev","--lean","--target=wasm32","-o","fault.wasm")
    run("node","--input-type=module","-e","""
import {readFileSync} from 'node:fs';
const {instance:{exports:w}}=await WebAssembly.instantiate(readFileSync('fault.wasm'));
const ptr=w.memory.grow(1)*65536;
if(w.laser_p3_mt_audit(ptr)!==0 || new Uint32Array(w.memory.buffer,ptr,1)[0]!==0)process.exit(1);
""")
    if path.stem!="directory":
        rows=Path("geometry/oracle/vectors.txt").read_text().splitlines()
        (build/"sample.txt").write_text("\n".join(r for r in rows if r.split()[0] in ("mesh_contact","sweep","shadow"))+"\n")
        run("node",Path("oracle/group.mjs").resolve(),"fault.wasm","sample.txt","p3_probe_geometry")


def test(path):
    wasm_linker()
    read=Path.read_text
    def amended(p,*a,**kw):
        if p==path:
            p=Path(os.environ["KMUTATE_ROOT"])/p.name
        return read(p,*a,**kw)
    Path.read_text=amended
    try:
        prepare(path)
    finally:
        Path.read_text=read


def sweep(path):
    work=build/("mutate-"+path.stem)
    work.mkdir(exist_ok=True)
    shutil.copyfile(path,work/path.name)
    env=dict(os.environ,P3_ROOT=str(Path.cwd()),P3_BUILD=str(build/("fault-"+path.stem)),PYTHONDONTWRITEBYTECODE="1")
    Path(env["P3_BUILD"]).mkdir(exist_ok=True)
    cmd='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; cd "$P3_ROOT" && python3 -B mesh/oracle/sweep.py test '+str(path)
    args=["kmutate",str(work/path.name),"--root",str(work),"--run",cmd,"--max","150","--jobs","1","--timeout","180","--out",str(build/(path.stem+".tsv"))]
    subprocess.run(args,check=True,env=env)


if __name__=="__main__":
    if sys.argv[1:2]==["test"]:
        test(Path(sys.argv[2]))
    else:
        for path in paths:
            if not sys.argv[1:] or path.stem in sys.argv[1:]: sweep(path)
