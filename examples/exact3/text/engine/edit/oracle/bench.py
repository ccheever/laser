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
    child = subprocess.Popen([exe,"--exact","stream_at_two_sizes","--nocapture"],
                             stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    log = child.stdout.read()
    _, status, usage = os.wait4(child.pid, 0)
    child.returncode = os.waitstatus_to_exitcode(status)
    elapsed = time.perf_counter_ns() - start
    assert status == 0 and "1 passed" in log, log
    return dict(ns=elapsed, peak_rss_bytes=usage.ru_maxrss*(1 if sys.platform=="darwin" else 1024),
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
