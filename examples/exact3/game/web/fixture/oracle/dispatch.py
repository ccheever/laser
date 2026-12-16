"""Probe the game through the pinned Rust host and the K phase decisions."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile


def build(w, run, mode):
    laser = os.environ["LASER"]
    src = Path("dispatch.lsrk")
    if mode != "fast":
        log = run(laser, "build", src, "--release", "--lean", "--emit-abi", w,
                  "--static-lib", w/"libdispatch.a")
        if mode == "build":
            run(laser, "build", src, "--release", "--lean", "--target=wasm32", "-o", w/"dispatch.wasm")
            return
    vectors = w/"dispatch_tests.lsrk"
    vectors.write_bytes(src.read_bytes()+b"\n"+Path("oracle/dispatch.lsrk").read_bytes())
    wasm = w/"dispatch_tests.wasm"
    run(laser, "build", vectors, "--release", "--lean", "--target=wasm32", "-o", wasm)
    node = Path(os.environ.get("TINY_DRIVER","../store/oracle/run.py")).with_name("replay.mjs")
    n = int(run("node", node, wasm))
    if mode == "fast":
        return
    r = json.loads(run(laser, "test", vectors, "--json", "--native-timeout-ms", "3600000"))
    assert r["ok"] and not r["entry_errors"] and r["passed"] == n > 0
    assert len(r["entries"]) == 1 and r["entries"][0]["status"] == "complete"
    assert Path(r["entries"][0]["path"]).resolve() == vectors.resolve()
    m = re.search(r"(\d+)/(\d+) CheckIr sites approved by Lean(?:, (\d+) residual)?", log)
    approved, sites, residual = map(int, m.groups("0"))
    return dict(lean_approved=approved, sites=sites, residual=residual, wasm=n, laser_test=n,
                arms=r["arms"], sha256=hashlib.sha256(vectors.read_bytes()).hexdigest())


if __name__ == "__main__":
    def execute(*cmd):
        return subprocess.check_output(cmd, text=True, stderr=subprocess.STDOUT)
    try:
        with tempfile.TemporaryDirectory(dir=os.environ["CARGO_TARGET_DIR"]) as tmp:
            print(build(Path(tmp), execute, sys.argv[1]))
    except subprocess.CalledProcessError as e:
        print(e.output)
        raise
