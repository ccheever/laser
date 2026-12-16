"""Paired process runs include ABI conversion in the linked measurement."""
from pathlib import Path
import json
import os
import re
import runpy
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[2]/"oracle"))
from run import run, scratch, laser, compiler_pin, here
from workspace import prepare
from groups import members, fragment
from integrate import flags_for

group = here/"itemize"
plan = runpy.run_path(str(group/"oracle/stage.py"))
source = "\n".join(fragment(here/p) for p in plan["support"])
source += "\n"+"\n".join(fragment(p) for p in members("itemize"))
(scratch/"engine.lsrk").write_text(source)
run(laser,"build","engine.lsrk","--release","--lean","--target=native64","--emit-abi","native")
run("clang","-std=c11","-O3","-ffp-contract=off","-c","native/engine.c","-o","engine.o")
run("ar","rcs","libengine.a","engine.o")
run("rustc","--crate-type=rlib","--crate-name","engine_k","--edition=2021","-O",
    "-L","native=.","-l","static=engine","native/engine.rs","-o","libengine_k.rlib")
executables = {}
for name in ["rust","linked"]:
    dest=prepare("bench_"+name)
    src=dest/"text/engine/src"
    if name=="linked": plan["stage"](src)
    with (src/"shaping.rs").open("a") as f: f.write((group/"oracle/bench.rs").read_text())
    flags=flags_for(True) if name=="linked" else {}
    output=run("cargo","test","--lib","--release","--offline","--locked","-p","exact-text",
               "--no-run","--message-format=json",cwd=dest,env=dict(os.environ,**flags))
    exe,=[x["executable"] for x in map(json.loads,(l for l in output.splitlines() if l.startswith("{"))) if x.get("executable")]
    executables[name]=exe
pairs=[]
for i in range(6):
    row={}
    for name in list(executables)[::1 if i%2==0 else -1]:
        cmd=["time","-f","RSS %M"] if sys.platform=="linux" else ["time","-l"]
        log=run(*cmd,executables[name],"te_itemize_bench","--nocapture")
        assert "test result: ok. 1 passed" in log
        rss=int(re.search(r"RSS (\d+)" if sys.platform=="linux" else r"(\d+)\s+maximum resident",log)[1])
        row[name]=dict(ns=int(re.search(r"CACHE_NS (\d+)",log)[1]),peak_kib=rss if sys.platform=="linux" else rss//1024)
    print(row,flush=True)
    pairs.append(row)
(scratch/"bench.json").write_text(json.dumps(dict(workload="RTL cache, 50 x 32768 glyphs",compiler=compiler_pin(),pairs=pairs),indent=2)+"\n")
