"""Use Cargo's actual release artifacts at the pin, including its transitive dependencies."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import subprocess as sp
import sys

lane = Path(os.environ["LANE_ROOT"])
s = lane / "scratch"
rust = lane / "rust"
laser = os.environ["LASER"]
os.environ["CARGO_MANIFEST_DIR"] = str(rust / "fs")
os.environ["K_BINDINGS"] = str(s / "efs.rs")
report = {"host": platform.platform(), "entry": "./check.sh"}
for key, name in [("rust_pin", "exact3"), ("compiler_pin", "compiler")]:
    report[key] = (Path(os.environ["KPORT"]) / (name+"-pin")).read_text().strip()
steps = {key: {"commands": []} for key in ["baseline", "rung1", "rung2", "wasm", "integration"]}
report.update(steps)
phase = steps["baseline"]


def run(*args, reject=False, **kw):
    cmd = shlex.join(list(map(str, args))).replace(laser, "$LASER").replace(str(lane), "$LANE_ROOT")
    phase["commands"].append(cmd)
    p = sp.run(args, text=True, capture_output=True, **kw)
    if bool(p.returncode) != reject:
        raise RuntimeError(cmd+"\n"+p.stderr+"\n"+p.stdout[-4000:])
    return p.stdout


def compile_rs(src, name, *args, deps=("exact_fs", "exact_grants", "tempfile")):
    extern = [v for lib in deps for v in ("--extern", lib+"="+libs[lib])]
    run("rustc", "--edition=2021", "-O", Path(src).resolve(), "-Ldependency="+str(s/"deps"),
        *extern, *args, "-o", s/name, cwd=rust)


def native():
    run(laser, "build", s/"efs.lsrk", "--lean", "--release", "--emit-abi", s,
        "--static-lib", s/"libefs.a")


def check():
    global phase, libs
    stock = run("cargo", "test", "--offline", "--locked", "--release", "-p", "exact-fs",
                "--message-format=json", cwd=rust)
    phase["passed"] = sum(map(int, re.findall(r"test result: ok. (\d+) passed", stock)))
    assert phase["passed"] == 7
    libs = {}
    (s/"deps").mkdir(exist_ok=True)
    for name in (s/"deps").glob("*"):
        if name.is_symlink():
            name.unlink()
    for line in stock.splitlines():
        if line.startswith("{"):
            row = json.loads(line)
            for path in row.get("filenames", []):
                if path.endswith((".rlib",".so")):
                    libs[row["target"]["name"]] = path
                    link = s/"deps"/Path(path).name
                    if not link.exists():
                        link.symlink_to(path)
    body = "\n".join(Path(f).read_text().expandtabs(2) for f in Path("order").read_text().split())
    (s/"efs.lsrk").write_text(body)
    report["source_sha256"] = hashlib.sha256(body.encode()).hexdigest()
    if sys.argv[1:] == ["bench"]:
        native()
        compile_rs("oracle/bench.rs", "bench", "--cfg", "bench", "-Lnative="+str(s), "-lstatic=efs")
        print(run(s/"bench"), end="")
        return
    phase = steps["rung2"]
    compile_rs("oracle/vectors.rs", "vectors")
    vectors = run(s/"vectors")
    helpers = Path("oracle/trace.lsrk").read_text().expandtabs(2)
    body += "\n"+helpers
    Path("oracle/vectors.txt").write_text(vectors)
    phase["vectors"] = vectors.count("pub fn test_efs_")
    replay = s/"replay.lsrk"
    replay.write_text(body+"\n"+vectors.expandtabs(2))
    test = json.loads(run(laser,"test",replay,"--json"))
    assert set(test["arms"]) == {"native-o3","native-asan-ubsan","pilot"}
    assert test["ok"] and test["passed"] == phase["vectors"] + helpers.count("pub fn test_efs_") > 0
    phase.update(arms=test["arms"], passed=test["passed"], refused=[])
    print("Three arms",test["passed"],flush=True)
    def mutate(row):
        suite, label, old, new = row.split("\t")
        assert old in body, label
        mutant = s/("mutant"+str(rows.index(row))+".lsrk")
        cases = [case for case in re.split(r"(?=^pub fn test_efs_)", vectors, flags=re.M)
                 if case.startswith("pub fn test_efs_"+suite)]
        assert cases, suite
        mutant.write_text(body.replace(old,new,1)+"\n"+"".join(cases).expandtabs(2))
        result = json.loads(run(laser,"test",mutant,"--json",reject=True))
        assert result["failed"], label
        return label
    rows=Path("oracle/mutations.tsv").read_text().splitlines()
    from concurrent.futures import ThreadPoolExecutor
    with ThreadPoolExecutor(max_workers=2) as pool:
        phase["refused"] = list(pool.map(mutate,rows))
    print("Mutations refused",len(phase["refused"]),flush=True)
    for target, key in [("native64","rung1"), ("wasm32","wasm")]:
        phase = steps[key]
        proof = json.loads(run(laser,"verify",s/"efs.lsrk","--target="+target,"--lean","--json"))
        assert proof["ok"] and proof["lean_certify_ok"]
        a = proof["lean_approved_sites"]
        phase.update(approved=a,residual=proof["lean_total_sites"]-a)
        print(target, "Lean",a,"approved",phase["residual"],"residual",flush=True)
        if key == "rung1":
            native()
        else:
            run(laser,"build",replay,"--target=wasm32","--lean","--release","-o",s/"efs.wasm")
            phase["passed"] = int(run("node","oracle/wasm.js",s/"efs.wasm").split()[-1])
            assert phase["passed"] == test["passed"]
    phase = steps["integration"]
    phase["tree"] = run("cargo","tree","--offline","--locked","-i","exact-fs",cwd=rust).strip().replace(str(lane),"$LANE_ROOT")
    phase["rung3"] = False
    print(phase["tree"])


if sys.argv[1:] == ["bench"]:
    check()
else:
    try:
        check()
    except Exception as e:
        report["failure"] = str(e)
        raise
    finally:
        Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
