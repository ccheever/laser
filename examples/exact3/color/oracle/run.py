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
import shutil
import identity
import artifacts
import guards
import parity

d = Path(os.environ["COLOR_BUILD"]).resolve()
target_root = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
laser = os.environ["LASER"]
bench = sys.argv[1:] == ["bench"]
k_only = sys.argv[1:] == ["k"]
if sys.argv[1:] and not (bench or k_only):
    sys.exit("usage: ./check.sh [bench|k]")
if not k_only:
    tree = Path(os.environ["RUST_TREE"]).resolve()
    pins = identity.identify(tree)
    if not bench:
        Path("evidence.json").unlink(missing_ok=True)
else:
    pins = identity.tools()
rungs = {str(i): {"commands": []} for i in range(1, 4)}
report = {
    **pins,
    "host": {"platform": platform.platform(), "machine": platform.machine(),
             **{name: subprocess.check_output([name, "--version"], text=True).splitlines()[0]
                for name in (("clang","node") if k_only else ("rustc","cargo","clang","node"))}},
    "rungs": rungs,
}

def run(rung, label, *args, **env):
    cmd = shlex.join([str(a) for a in args])
    cmd = " ".join([f"{k}={v}" for k,v in env.items()] + [cmd])
    cmd = cmd.replace(laser, "$LASER").replace(str(d), "$COLOR_BUILD")
    cmd = cmd.replace(str(target_root), "$CARGO_TARGET_DIR")
    if not k_only:
        cmd = cmd.replace(str(tree), "$RUST_TREE")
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

x86 = platform.machine().lower() in ("x86_64", "amd64")
vectors = Path("oracle/vectors.x86_64.bin" if x86 else "oracle/vectors.bin")
blocks = Path("oracle/cases_x86_64.lsrk" if x86 else "oracle/cases.lsrk")
files = Path("join").read_text().splitlines()
if x86:
    files[files.index("platform.lsrk")] = "platform_x86_64.lsrk"
source = b"".join(Path(file).read_bytes() for file in files)
definitions = re.findall(rb"^(?:pub )?(?:fn|record|sum|const|owner) (\w+)",source,re.M)
assert len(set(definitions)) == len(definitions)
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
    one["verification"] = {key: check[key] for key in ("ok","certify_ok","verification_mode","total_fns","verified_fns","errors")}
    one["wasm32"] = lean(run(1,"library-wasm",laser,"build",library,"--release","--lean",
                                "--target=wasm32","-o",d/"library/color.wasm"))

two = rungs["2"]
two["lean_with_probes"] = lean(run(2,"native",laser,"build",d/"color.lsrk",*native,d/"native"))
obj = d/"native/color.o"
run(2,"compile","clang","-std=c11","-O3","-ffp-contract=off","-c",d/"native/color.c","-o",obj)
def driver(name, source, deps, link=(), rung=2):
    flags = artifacts.flags(reference, deps)
    run(rung,name+"-build","rustc","--edition=2021","-Copt-level=3","-Clto=thin",
        "-Ccodegen-units=1","-Cpanic=abort",source,*flags,*link,"-o",d/name)

if not bench:
    if k_only:
        shutil.copy(vectors,d/"vectors.bin")
    else:
        run(2,"reference-copy","python3","oracle/reference.py")
        reference = run(2,"reference-build",*cargo("reference","build","exact-color"),"-p","exact-num","-p","libm","--message-format=json")
        shutil.copy("oracle/cases.txt",d)
        shutil.copy("oracle/names.txt",d)
        run(2,"instrument","python3","oracle/harvest.py")
        driver("harvest",d/"harvest.rs",["libm","exact_num","exact_color"])
        with (d/"vectors.bin").open("wb") as f:
            subprocess.run([d/"harvest"],stdout=f,check=True)
        two["commands"].append("$COLOR_BUILD/harvest > $COLOR_BUILD/vectors.bin")
    run(2,"compare-vectors","cmp",vectors,d/"vectors.bin")
    two["vector_sha256"] = identity.digest(vectors)
    run(2,"pack","python3","oracle/pack.py")
    counts = json.loads((d/"counts.json").read_text())
    two["replay"] = counts
    run(2,"compare-blocks","cmp",blocks,d/"cases.lsrk")
    if not k_only:
        two["rust_tests"] = sum(suite(run(2,"reference",*cargo("reference","test","exact-color"))))
        assert two["rust_tests"] == len(counts["groups"]) == 22
    test = d/"replay.lsrk"
    test.write_bytes(probe + guards.predicates(source.decode()).encode() + b"".join(Path(p).read_bytes() for p in (
        "oracle/primaries.lsrk","oracle/replay.lsrk","tests.lsrk",blocks)))
    n = counts["blocks"] + Path("tests.lsrk").read_text().count("fn test_color_")
    tests = parity.inspect(test, run(2,"parity",laser,"test",test,"--target=native64","--json"))
    assert tests["ok"] and tests["passed"] == n
    two["test_report_version"] = tests["test_report_version"]
    two["passed_per_arm"] = dict.fromkeys(("native","asan_ubsan","pilot"),tests["passed"])
    two["wasm_lean"] = lean(run(2,"wasm-build",laser,"build",test,"--target=wasm32",
                                  "--release","--lean","-o",d/"replay.wasm"))
    wasm = run(2,"wasm-test","node","oracle/wasm.js",d/"replay.wasm",str(n),vectors)
    print(wasm)
    two["wasm_passed"] = int(re.search(r"Wasm32 passed (\d+)",wasm)[1])
    two["wasm_raw_triples"] = int(re.search(r"Matched raw ABI triples (\d+)",wasm)[1])
    two["wasm_boundary_calls"] = int(re.search(r"Matched (\d+) ABI boundary calls",wasm)[1])
    assert two["wasm_passed"] == n and two["wasm_raw_triples"] == counts["operations"]["27"]
    assert two["wasm_boundary_calls"] == 14
    if k_only:
        print(f"Rust-free replay passed {n} blocks per arm")
        sys.exit(0)
    for path in ["oracle/cases.txt","oracle/names.txt","oracle/compare.rs","oracle/generated.rs",tree/"color/src/named.rs",vectors]:
        shutil.copy(path,d/"native"/("vectors.bin" if path==vectors else Path(path).name))
    deps = ["libm","exact_num","exact_color"]
    driver("compare",d/"native/compare.rs",deps,[f"-Clink-arg={obj}"])
    log = run(2,"direct",d/"compare")
    two["direct"] = [s for s in log.splitlines() if s.startswith("Matched ")]
    assert len(two["direct"]) == 11
    two["generated_per_parser"] = int(re.search(r"Matched (\d+) generated inputs each",log)[1])
    assert two["generated_per_parser"] >= 1_000_000
    run(2,"seeds","python3","oracle/mutations.py")
    two["rejections"] = json.loads((d/"mutations.json").read_text())
    two["mutations_rejected"] = len(two["rejections"])
    assert two["mutations_rejected"] == 53
else:
    run(2,"reference-copy","python3","oracle/reference.py")
    run(2,"reference-build",*cargo("reference","build","exact-color"),"--message-format=json")

run(3,"adapter","python3","oracle/reference.py","integrated")
shutil.copy("oracle/adapter/tables.rs",d/"native")
run(3,"generate-constants","rustc","--edition=2021","-O",f"-Clink-arg={obj}",
    d/"native/tables.rs","-o",d/"tables")
(d/"integrated/color/src/tables.rs").write_text(run(3,"constants",d/"tables"))
run(3,"unchanged-color","cmp",d/"integrated/color/src/tests.rs",tree/"color/src/tests.rs")
run(3,"unchanged-motion","diff","-qr",d/"integrated/motion",tree/"motion")
target = d/"adapter-target"
if bench:
    run(3,"adapter-build",*cargo("integrated","build","exact-color"),"--target-dir",target,"--message-format=json")
    print(run(3,"bench","python3","oracle/bench.py"))
else:
    three = rungs["3"]
    run(3,"observe-copy","python3","oracle/observe.py")
    driver("observe",d/"observer/observe.rs",deps,[f"-Clink-arg={obj}"],rung=3)
    observer = run(3,"observe",d/"observe").strip()
    passed, refused = map(int,re.fullmatch(r"Matched (\d+) adapter entries and rejected (\d+) early returns",observer).groups())
    assert passed == refused == 26
    three["adapter_entries"] = passed
    three["rejected_bypasses"] = refused
    # Force relinking if the emitted object changes independently of the bindings.
    key = hashlib.sha256(obj.read_bytes()).hexdigest()[:16]
    linked = d/f"native/color-{key}.o"
    linked.write_bytes(obj.read_bytes())
    for package, wanted in [("exact-color",22), ("exact-motion",273)]:
        log = run(3,package,*cargo("integrated","test",package),"--target-dir",target,
                  CARGO_ENCODED_RUSTFLAGS=f"-Clink-arg={linked}")
        three[package] = dict(passed=sum(suite(log)), suites=suite(log))
        assert three[package]["passed"] == wanted
    assert pins == identity.identify(tree)
    Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
    print("Wrote evidence.json",counts["vectors"],"vectors",n,"tests per arm",
          two["mutations_rejected"],"mutations",three["exact-color"],three["exact-motion"])
