import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path
import linker

here = Path.cwd()
env = os.environ
laser = env["LASER"]
work = Path(env["CARGO_TARGET_DIR"]).resolve() / "runtime-cases"
work.mkdir(exist_ok=True, parents=True)
cli = Path(env["RUST_TREE"]).resolve() / "contract/cli"
mode = sys.argv[1] if len(sys.argv) > 1 else "check"
report = {"host": platform.platform(), "machine": platform.machine(), "commands": []}

def run(label, command, cwd=work, **kw):
    report["commands"].append([label, *[str(a).replace(str(work), "$WORK").replace(
        str(cli), "$CLI").replace(laser, "$LASER") for a in command]])
    p = subprocess.run(command, cwd=cwd, text=True, capture_output=True, **kw)
    (work / (label+".log")).write_text(p.stdout + p.stderr)
    if p.returncode:
        print((p.stdout+p.stderr)[-3500:], file=sys.stderr)
        raise SystemExit(f"{label} failed ({p.returncode})")
    return p.stdout

def rust():
    artifacts = run("cargo", ["cargo", "test", "--offline", "--locked", "-p", "contract",
                    "--test", "behavior", "--test", "it", "--no-run", "--message-format=json"], cli)
    libs = {}
    deps = work / "deps"
    if deps.exists(): shutil.rmtree(deps)
    deps.mkdir()
    for line in artifacts.splitlines():
        item = json.loads(line)
        if item["reason"] != "compiler-artifact": continue
        for f in map(Path, item["filenames"]):
            if f.suffix not in (".rlib", ".so", ".dylib"): continue
            dst = deps / f.name
            if not dst.exists(): dst.symlink_to(f)
            libs[item["target"]["name"]] = dst
    (work/"support").unlink(missing_ok=True)
    (work/"support").symlink_to(cli/"tests/support")
    shutil.copy("oracle/harvest.rs", work)
    src = (cli/"tests/behavior.rs").read_text()
    src = src[src.index("#[test]"):].replace("    assert_eq!", Path("oracle/scene.rs").read_text()+"    assert_eq!")
    (work/"behavior.rs").write_text("use crate::exact_runner;\n"+src)
    cmd = ["rustc", "--test", "--edition=2024", "harvest.rs", "-Ldependency=deps"]
    for name, path in sorted(libs.items()):
        if name.startswith("exact_") or name in ("contract", "contract_syntax", "contract_lower", "sha2", "serde_json"):
            cmd += ["--extern", f"{name}=deps/{path.name}"]
    run("link", cmd, env=dict(env, CARGO_MANIFEST_DIR=str(cli)))
    trace = work/"trace"
    trace.unlink(missing_ok=True)
    result = run("harvest", ["./harvest", "--test-threads=1"], env=dict(env, TRACE=str(trace)))
    report["rust_cases"] = int(re.search(r"(\d+) passed",result)[1])
    return trace.read_text()

def array(name, data):
    return [f"var {name}: FixedArray[u32,{max(1,len(data))}]=fixed_new()"] + [
        f"{name}[{i}]={x}" for i,x in enumerate(data) if x]

def scene(nodes, children, expected):
    lines = array("nodes", nodes) + array("kids", children)
    lines += ["var result: FixedArray[u32,3]=fixed_new()",
              f"let ok=cli_runtime_scene(nodes: nodes.as_slice().take({len(nodes)}), children: kids.as_slice().take({len(children)}), edit result: result.as_mut_slice())"]
    if expected is None: return lines+["return not ok and result[0]==0 and result[1]==0 and result[2]==0"]
    return lines+["return ok"+"".join(f" and result[{i}]=={x}" for i,x in enumerate(expected))]

def replay(trace):
    source = Path("scene.lsrk").read_text()
    for i,line in enumerate(trace.splitlines()):
        name, (kind,*args) = json.loads(line)
        lines = scene(*args)
        source += f"\npub fn test_cli_runtime_cases_{kind}_{i}() -> bool:\n\t"+"\n\t".join(lines)+"\n"
    (work/"cases.lsrk").write_text(source)
    decision = linker.probe(work)
    report["linker"] = decision
    r = json.loads(run("test",[laser,"test","cases.lsrk","--json"],env=linker.test_env(work,decision)))
    linker.tested(r,"cases.lsrk")
    report["replay"] = {k:r[k] for k in ("arms","passed","failed")}
    print(report["replay"])

def build():
    shutil.copy("scene.lsrk",work)
    for target, opts in [("native64",["--emit-abi","abi","--static-lib","libscene.a"]),
                         ("wasm32",["--wasm-export","laser_cli_runtime_scene","-o","scene.wasm"])]:
        data=json.loads(run(target,[laser,"build","scene.lsrk","--release","--lean","--target="+target,*opts,"--json"]))
        assert data["ok"] and data["verification_mode"]=="lean4"
        report[target]={k:data[k] for k in ("lean_total","lean_approved")}
        report[target]["residual"]=data["lean_total"]-data["lean_approved"]

if __name__ == "__main__":
    report["compiler"] = run("compiler",[laser,"--version"]).strip()
    assert env["K_PIN"] in report["compiler"]
    if mode == "build":
        build()
        sys.exit()
    vectors = Path("oracle/vectors.jsonl")
    if mode != "replay":
        report.update(exact3=env["EXACT3_PIN"], rustc=run("rustc",["rustc","--version"]).strip())
        trace = rust()
        if mode == "capture": vectors.write_text(trace)
        assert trace == vectors.read_text(), "Rust observations changed, inspect $WORK/trace"
        build()
    replay(vectors.read_text())
    if mode != "replay": Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
