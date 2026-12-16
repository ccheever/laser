"""Build the Rust reference expression and the production K binding afresh."""
import json
import os
from pathlib import Path
import platform
import runpy
import sys

group = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(group.parent / "oracle"))
from run import run, compiler_pin, scratch, laser, commands, rust_pin
from groups import fragment, members
from assemble import link_contracts
from workspace import prepare

plan = runpy.run_path(str(group / "oracle/stage.py"))
source = "\n".join(fragment(group.parent/p) for p in plan["support"])
source += "\n" + "\n".join(fragment(p) for p in members("selection"))
(scratch/"bench.lsrk").write_text(link_contracts(source))
run(laser, "build", "bench.lsrk", "--release", "--lean", "--target=native64", "--emit-abi", "api")
run("clang","-O3","-ffp-contract=off","-c","api/bench.c","-o","bench.o")
run("ar","rcs","libbench.a","bench.o")
run("rustc","--edition=2021","--crate-type=rlib","--crate-name","engine_k","-O","-L","native=.",
    "-l","static=bench","api/bench.rs","-o","libbench_k.rlib")
engine = prepare("benchmark")/"text/engine/src"
plan["observe"](engine)
width = (engine/"lines.rs").read_text().split("fn te_width(",1)[1].split("\n}",1)[0]
(scratch/"time.rs").write_text((group/"oracle/bench.rs").read_text()+"\nfn te_width("+width+"\n}\n")
run("rustc","--edition=2021","-O","time.rs","--extern","engine_k=libbench_k.rlib","-L","native=.","-o","measure")
def sample(arm):
    pipe = os.pipe()
    pid = os.fork()
    if not pid:
        os.dup2(pipe[1],1)
        os.chdir(scratch)
        os.execl("./measure","measure",arm)
    os.close(pipe[1])
    with os.fdopen(pipe[0]) as f:
        ns, result = f.read().split()
    _, status, usage = os.wait4(pid,0)
    assert status == 0
    return dict(arm=arm,ns=int(ns),checksum=result,peak_rss=usage.ru_maxrss)
samples = [[sample(a) for a in arms] for arms in [("rust","rust")]+[("rust","k"),("k","rust")]*3]
assert len({v["checksum"] for row in samples for v in row}) == 1
data = dict(workload="2M settled offers",samples=samples,host=platform.platform(),
            rss_units="bytes" if sys.platform=="darwin" else "KiB",compiler=compiler_pin(),
            rust=rust_pin,rustc=run("rustc","--version").strip(),commands=commands)
print(json.dumps(samples))
(group/"bench.json").write_text(json.dumps(data,indent=2)+"\n")
