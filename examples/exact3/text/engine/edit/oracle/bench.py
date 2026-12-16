"""Measure the pinned streaming test, keeping Cargo and compilation outside timing."""
import json
import os
from pathlib import Path
import platform
import subprocess
import sys
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "oracle"))
from run import compiler_pin, scratch
from integrate import flags_for

def executable(name):
    env = dict(os.environ)
    if name == "integrated":
        env.update(flags_for(True))
    command = ["cargo","test","--locked","--offline","--release","-p","exact-text",
               "--test","streaming_edits","--no-run","--message-format=json"]
    lines = subprocess.check_output(command, cwd=scratch/name, text=True, env=env)
    return next(msg["executable"] for msg in map(json.loads, lines.splitlines())
                if msg.get("executable") and msg["target"]["name"] == "streaming_edits")

def sample(exe):
    start = time.perf_counter_ns()
    if sys.platform=="darwin":
        measure=["/usr/bin/time","-l"]
    else:
        measure=["/usr/bin/time","-f","peak_kib=%M"]
    log = subprocess.check_output([*measure,exe,"--exact","stream_at_two_sizes","--nocapture"],
                             stderr=subprocess.STDOUT, text=True)
    elapsed = time.perf_counter_ns() - start
    assert "1 passed" in log, log
    if sys.platform=="darwin":
        rss=int(next(s.split()[0] for s in log.splitlines() if "maximum resident set size" in s))
    else:
        rss=1024*int(next(s.split("=")[1] for s in log.splitlines() if s.startswith("peak_kib=")))
    return dict(ns=elapsed, peak_rss_bytes=rss,
                output=next(s for s in log.splitlines() if s.startswith("500 and 4000 appends:")))

def bench():
    paths = {k:executable(k) for k in ("stock","integrated")}
    pairs = []
    for i in range(6):
        order = list(paths) if i%2 else list(reversed(paths))
        pair = {k:sample(paths[k]) for k in order}
        assert pair["integrated"]["output"] == pair["stock"]["output"]
        if i:
            print(pair,flush=True)
            pairs.append(pair)
    data = dict(workload="stream_at_two_sizes", compiler_pin=compiler_pin(), host=platform.platform(),
                rustc=subprocess.check_output(["rustc","--version"],text=True).strip(), pairs=pairs)
    Path("bench.json").write_text(json.dumps(data,indent=2)+"\n")

if __name__=="__main__":
    bench()

def prepare_benchmark():
    """Build fresh release libraries. Skip test-only fault dispatch and vectors."""
    import runpy
    from groups import fragment, members
    from run import run, here, laser
    from workspace import prepare
    plan=runpy.run_path(str(Path(__file__).with_name("stage.py")))
    prepare("stock")
    staged=prepare("integrated")
    paths=[here/p for p in plan["support"]]+members("edit")
    (scratch/"engine.lsrk").write_text("\n".join(fragment(p) for p in paths)+"\n")
    run(laser,"build","engine.lsrk","--release","--lean","--target=native64","--emit-abi","native")
    run("clang","-std=c11","-O3","-ffp-contract=off","-c","native/engine.c","-o","engine.o")
    run("ar","rcs","libengine.a","engine.o")
    run("rustc","--crate-type=rlib","--crate-name","engine_k","--edition=2021","-O",
        "-L","native=.","-l","static=engine","native/engine.rs","-o","libengine_k.rlib")
    plan["stage"](staged/"text/engine/src")
