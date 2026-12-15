"""Build in scratch. A refused mutation must fail a value assertion."""
from pathlib import Path
import hashlib
import json
import os
import platform
import re
import shutil
import subprocess
import sys

tmp = Path(os.environ["TMPDIR"]).resolve()
tree = Path(os.environ["RUST_TREE"]).resolve()
laser = os.environ["LASER"]
abi = tmp / "abi"
mode = sys.argv[1] if len(sys.argv)>1 else "check"
app = tree / "engine/core-engine/src/app.rs"
cases = tree / "engine/core-engine/tests/multi_window_1212.rs"


def run(*args, cwd=None, reject=False):
    p = subprocess.run(args, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if reject:
        assert p.returncode and "FAIL test_ce_" in p.stdout and "3-arm parity" in p.stdout, p.stdout[-1200:]
    elif p.returncode:
        print(p.stdout[-2600:], flush=True)
        p.check_returncode()
    return p.stdout.strip()


def build(source):
    src = tmp / "windows.lsrk"
    src.write_text(source)
    stats = {}
    for arch in ("native64", "wasm32"):
        flags = ["--lean", "--target="+arch]
        data = json.loads(run(laser, "verify", src, *flags, "--json"))
        assert data["ok"] and data["lean_certify_ok"] and data["verification_mode"] == "lean4"
        ok = data["lean_approved_sites"]
        stats[arch] = dict(approved=ok, residual=data["lean_total_sites"]-ok)
        opts = ["--emit-abi", abi, "--static-lib", abi/"libwindows.a"] if arch=="native64" else ["-o", tmp/"windows.wasm"]
        run(laser, "build", src, *flags, "--release", *opts)
    return dict(sites=stats, commands=["laser verify windows.lsrk --lean --target=ARCH --json",
                "laser build windows.lsrk --lean --target=ARCH --release (native ABI archive or wasm)"])


def wake():
    # Compile the exact source section in the same module for access to the
    # private atomic. Both timed branches sample it with Acquire.
    text = app.read_text()
    src = tmp/"wake.rs"
    src.write_text(text[text.index("use std::sync::atomic"):text.index("#[derive(Clone, Debug)]")]
                   + Path("oracle/wake.rs").read_text())
    os.environ["CE_BINDINGS"] = str(abi/"windows.rs")
    run("rustc", "--edition=2021", "-O", src, "-L", abi, "-lstatic=windows", "-o", tmp/"wake")
    if mode == "bench":
        print(run(tmp/"wake", "bench"))
        return
    out = run(tmp/"wake")
    assert out == Path("oracle/wake.txt").read_text().strip()


def wake_cases():
    body = ["@export_abi", "fn test_ce_windows_wake() -> bool:",
            "\tvar closed=ce_window_waker_new()", "\tvar n: u32=0"]
    for line in Path("oracle/wake.txt").read_text().splitlines():
        action, state, n = line.split()
        body.append("\tclosed=ce_window_waker_close()" if action=="close" else
                    "\tif ce_window_waker_wake(closed): n+=1")
        body.append(f"\tif ce_window_waker_is_closed(closed)!={state} or n!={n}: return false")
    return "\n".join(body+["\treturn closed==1", ""])


def replay(source, tests, faults):
    path = tmp / "replay.lsrk"
    path.write_text(source+"\n"+tests)
    answer = run(laser, "test", path)
    print(answer[-260:], flush=True)
    n, total = map(int, re.search(r"(\d+)/(\d+) passed", answer).groups())
    assert n == total and n > 0 and "3-arm parity" in answer
    wasm = tmp / "replay.wasm"
    run(laser, "build", path, "--lean", "--target=wasm32", "--release", "-o", wasm)
    assert int(run("node", "oracle/wasm_test.js", wasm)) == n
    for key, (a,b) in faults.items():
        assert source.count(a)==1, key
        path.write_text(source.replace(a,b)+"\n"+tests)
        run(laser, "test", path, reject=True)
    path.write_text(source+"\n"+tests)
    return dict(commands=["rustc -O wake.rs (unmodified WindowWaker excerpt)", "wake",
                "laser test replay.lsrk", "laser build replay.lsrk --lean --release --target=wasm32 -o replay.wasm",
                "node oracle/wasm_test.js replay.wasm", "laser test per seeded mutation"],
                tests=n, wasm=n, arms=["optimized","forced ASan/UBSan","Pilot"], refused=list(faults))


def main():
    import build as files, replay as vectors
    source = files.implementation()
    tests = wake_cases()+"\n"+vectors.generate()
    one = build(source)
    wake()
    if mode=="bench":
        return
    two = replay(source, tests, dict(cancel=("return not ce_window_waker_is_closed", "return ce_window_waker_is_closed")))
    pins = Path(os.environ["KPORT"])
    evidence = dict(host=platform.platform(), rustc=run("rustc","--version"),
                    compiler=(pins/"compiler-pin").read_text().strip(),
                    exact3=(pins/"exact3-pin").read_text().strip(),
                    sha256={f.name: hashlib.sha256(f.read_bytes()).hexdigest() for f in (app,cases,Path(laser))},
                    rungs={1:one,2:two})
    Path("evidence.json").write_text(json.dumps(evidence, indent=2)+"\n")


if __name__=="__main__":
    main()
