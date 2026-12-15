"""Single command for the pinned color evidence. A failed command stops the run."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import subprocess
import sys

root = Path(os.environ["LANE_ROOT"])
d = root / "scratch"
laser = os.environ["LASER"]
bench = sys.argv[1:] == ["bench"]
if sys.argv[1:] and not bench:
    sys.exit("usage: ./check.sh [bench]")
if not bench:
    Path("evidence.json").unlink(missing_ok=True)
pin = Path(os.environ["KPORT"]) / "compiler-pin"
rungs = {str(i): {"commands": []} for i in range(1, 4)}
report = {
    "rust_pin": "fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
    "compiler_pin": pin.read_text().strip(),
    "host": {"platform": platform.platform(), "machine": platform.machine(),
             **{name: subprocess.check_output([name, "--version"], text=True).splitlines()[0]
                for name in ("rustc", "clang", "node")}},
    "source_sha256": {str(p.relative_to(root/"rust")): hashlib.sha256(p.read_bytes()).hexdigest()
                      for p in sorted((root/"rust/color/src").glob("*.rs"))},
    "rungs": rungs,
}

def run(rung, label, *args, **env):
    cmd = shlex.join([str(a) for a in args])
    cmd = " ".join([f"{k}={v}" for k,v in env.items()] + [cmd])
    cmd = cmd.replace(laser, "$LASER").replace(str(root), "$LANE_ROOT")
    print(label, cmd, flush=True)
    proc = subprocess.run(args, env={**os.environ, **env}, stdout=subprocess.PIPE,
                          stderr=subprocess.STDOUT, text=True)
    (d/"logs"/label).write_text(proc.stdout)
    if proc.returncode:
        print(proc.stdout[-3000:])
        raise SystemExit(proc.returncode)
    rungs[str(rung)]["commands"].append(cmd)
    return proc.stdout

def lean(output):
    m = re.search(r"(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual",output)
    if m:
        yes, total, left = map(int,m.groups())
    else:
        yes, total = map(int,re.search(r"LEAN (\d+)/(\d+)",output).groups())
        left = total - yes
    assert yes + left == total
    return dict(approved=yes, total=total, residual=left)

def suite(log):
    results = re.findall(r"test result: ok\. (\d+) passed; 0 failed; 0 ignored;",log)
    assert results
    return [int(v) for v in results if int(v)]

def cargo(which, action, package):
    return ["cargo", action, "--manifest-path", d/which/"Cargo.toml",
            "--release", "--offline", "--locked", "-p", package]

files = Path("join").read_text().splitlines()
source = b"".join(Path(file).read_bytes() for file in files)
library = d/"library/color.lsrk"
library.write_bytes(source)
probe = source + Path("oracle/probe.lsrk").read_bytes()
(d/"color.lsrk").write_bytes(probe)
native = ["--release","--lean","--target=native64","--emit-abi"]
if not bench:
    one = rungs["1"]
    one["joined_files"] = files
    one["sha256"] = hashlib.sha256(source).hexdigest()
    one["lean"] = lean(run(1,"library",laser,"build",library,*native,d/"library"))
    check = json.loads(run(1,"verify",laser,"verify",library,"--lean","--target=native64","--json"))
    assert check["ok"] and check["certify_ok"] and check["verification_mode"] == "lean4"
    one["verification"] = {key: check[key] for key in ("ok","certify_ok","verification_mode","total_fns")}
    one["wasm32"] = lean(run(1,"library-wasm",laser,"build",library,"--release","--lean",
                                "--target=wasm32","-o",d/"library/color.wasm"))

two = rungs["2"]
two["lean_with_probes"] = lean(run(2,"native",laser,"build",d/"color.lsrk",*native,d/"native"))
obj = d/"native/color.o"
run(2,"compile","clang","-std=c11","-O3","-ffp-contract=off","-c",d/"native/color.c","-o",obj)
if not bench:
    run(2,"harvest","bash","oracle/harvest.sh")
    run(2,"compare-vectors","cmp","oracle/vectors.bin",d/"vectors.bin")
    two["vector_sha256"] = hashlib.sha256(Path("oracle/vectors.bin").read_bytes()).hexdigest()
    run(2,"pack","python3","oracle/pack.py")
    counts = json.loads((d/"counts.json").read_text())
    two["replay"] = counts
    two["rust_tests"] = sum(suite(run(2,"reference",*cargo("reference","test","exact-color"))))
    assert two["rust_tests"] == len(counts["groups"]) == 22
    test = d/"replay.lsrk"
    test.write_bytes(probe + b"".join(Path(p).read_bytes() for p in (
        "oracle/primaries.lsrk","oracle/replay.lsrk","tests.lsrk",d/"cases.lsrk")))
    n = counts["blocks"] + 1
    log = run(2,"parity",laser,"test",test,"--target=native64")
    assert f"{n}/{n} passed (Native -O3 == ASan/UBSan == Pilot)" in log
    two["passed_per_arm"] = dict(native=n,asan_ubsan=n,pilot=n)
    two["wasm_lean"] = lean(run(2,"wasm-build",laser,"build",test,"--target=wasm32",
                                  "--release","--lean","-o",d/"replay.wasm"))
    run(2,"wasm-test","node","oracle/wasm.js",d/"replay.wasm",str(n))
    two["wasm_passed"] = n
    log = run(2,"direct","bash","oracle/compare.sh")
    two["direct"] = [s for s in log.splitlines() if s.startswith("Matched ")]
    assert len(two["direct"]) == 7
    run(2,"seeds","python3","oracle/mutations.py")
    two["rejections"] = json.loads((d/"mutations.json").read_text())
    two["mutations_rejected"] = len(two["rejections"])
    assert two["mutations_rejected"] == 41
else:
    run(2,"reference-copy","python3","oracle/reference.py")
    run(2,"reference-build",*cargo("reference","build","exact-color"))

run(3,"adapter","bash","oracle/adapter/build.sh")
target = d/"adapter-target"
if bench:
    run(3,"adapter-build",*cargo("integrated","build","exact-color"),"--target-dir",target)
    print(run(3,"bench","python3","oracle/bench.py"))
else:
    three = rungs["3"]
    # Force relinking if the emitted object changes independently of the bindings.
    key = hashlib.sha256(obj.read_bytes()).hexdigest()[:16]
    linked = d/f"native/color-{key}.o"
    linked.write_bytes(obj.read_bytes())
    for package, wanted in [("exact-color",22), ("exact-motion",273)]:
        log = run(3,package,*cargo("integrated","test",package),"--target-dir",target,
                  RUSTFLAGS=f"-Clink-arg={linked}")
        three[package] = dict(passed=sum(suite(log)), suites=suite(log))
        assert three[package]["passed"] == wanted
    assert pin.read_text().strip() == report["compiler_pin"]
    Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
    print("Wrote evidence.json",counts["vectors"],"vectors",n,"tests per arm",
          two["mutations_rejected"],"mutations",three["exact-color"],three["exact-motion"])
