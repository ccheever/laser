"""Rebuild immutable Rust answers, then run K, mutation and overlay checks."""
from pathlib import Path
from integrate import benchmark, overlay, suites
import csv, hashlib, json, os, platform, re, shlex, shutil, subprocess, sys

rust = Path(os.environ["RUST_TREE"]) if "RUST_TREE" in os.environ else None
target = Path(os.environ["CARGO_TARGET_DIR"])
work = target / "ks-build"
laser = shutil.which(os.environ["LASER"])
assert laser, "LASER must be an executable"
abi = work / "abi"
oracle = Path("oracle")
arms = ["native-o3", "native-asan-ubsan", "pilot"]
report = dict(rust_pin="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
              compiler_pin=os.environ.get("LASER_PIN","dc92ac9bdf9c69cb80b57c2959c232341494323a"),
              host=platform.platform(), setup={}, rung1={}, rung2={}, rung3={},
              wasm32={}, crate_rung3=False, failures=[])
bench = sys.argv[1:]==["bench"]
standalone = sys.argv[1:]==["build"]
assert bench or standalone or not sys.argv[1:]
stage = report["setup"]


def run(*args, env=None, rejected=False):
    cmd = shlex.join(list(map(str, args)))
    if env:
        cmd = " ".join(k+"="+shlex.quote(v) for k,v in env.items())+" "+cmd
    stage.setdefault("commands", []).append(cmd.replace(str(target), "$CARGO_TARGET_DIR").replace(laser, "$LASER"))
    result = subprocess.run(args, env=dict(os.environ, **(env or {})), text=True, capture_output=True)
    if bool(result.returncode) != rejected:
        raise RuntimeError(f"{cmd} returned {result.returncode}\n{result.stdout}\n{result.stderr}")
    return result.stdout+result.stderr if "test" in args and args[0]=="cargo" else result.stdout


def workspace(folder):
    # The root workspace also resolves unrelated Ibex Git packages.
    dest = work/folder
    members = ["host/svg-file","kernel/style","color","num","motion","kernel/schema","svg-parse"]
    for part in members+["kernel/tables"]:
        shutil.copytree(rust/part, dest/part)
    manifest = (rust/"Cargo.toml").read_text()
    text = '[workspace]\nresolver="2"\nmembers='+json.dumps(members)+'\n'
    text += "[workspace.package]"+manifest.split("[workspace.package]")[1].split("\n\n")[0]+"\n"
    text += "[profile.release]"+manifest.split("[profile.release]")[1].split("[profile.web]")[0]
    (dest/"Cargo.toml").write_text(text)
    shutil.copy(oracle/"Cargo.lock", dest)
    return dest


def cargo(folder, action, *args, env=None):
    return run("cargo", action, "--release", "--offline", "--locked",
               "--manifest-path", work/folder/"Cargo.toml", "--target-dir", Path(os.environ["CARGO_TARGET_DIR"])/folder, *args, env=env)


def harvest():
    w = workspace("stock")
    examples = w/"kernel/style/examples"
    examples.mkdir(exist_ok=True)
    shutil.copy(oracle/"harvest.rs", examples)
    # Private helper in the same source, outside the public Rust surface.
    style = (w/"kernel/style/src/style.rs").read_text()
    (examples/"pixel.inc").write_text("use exact_num::css_f64 as parse_css_number;\n"+re.search(
        r"(?ms)^pub\(crate\) fn parse_pixel_length.*?^}",style)[0]+"\n")
    data = cargo("stock","run","-p","exact-kernel-style","--example","harvest")
    stage["vector_sha256"] = hashlib.sha256(data.encode()).hexdigest()
    assert data and data == (oracle/"vectors.txt").read_text(), "Rust vector drift"
    groups = {}
    for row in data.splitlines():
        group, raw = row.split()
        groups.setdefault(group, []).append(bytes.fromhex(raw))
    stage["vectors"] = {key:len(rows) for key,rows in groups.items()}
    tests = {}
    for key, rows in groups.items():
        payload = "".join("\\x%02x"%b for b in b"".join(rows))
        tests[key] = f'const KS_{key.upper()}: Slice[u8]=b"{payload}"\n'+(oracle/(key+".lsrk")).read_text()
    return tests


def source(files):
    return "\n".join(re.sub('^from .* import .*$', '', Path(f+".lsrk").read_text(), flags=re.M)
                     for f in files)+"\n"


def verify(path, arch):
    meta = json.loads(run(laser,"verify",path,"--lean","--target="+arch,"--json"))
    assert meta["ok"] and meta["lean_certify_ok"] and meta["verification_mode"]=="lean4"
    count = meta["lean_approved_sites"]
    stage[arch] = dict(approved=count, residual=meta["lean_total_sites"]-count,
                       functions=meta["total_fns"], verified=meta["verified_fns"])


def replay(body, cases):
    global stage
    stage = report["rung2"]
    stage["vectors"] = report["setup"]["vectors"]
    src = work/"replay.lsrk"
    src.write_text(body+"\n".join(cases.values()))
    result = json.loads(run(laser,"test",src,"--json"))
    assert result["ok"] and result["arms"]==arms and result["passed"]>=len(cases)
    stage.update(arms=arms,passed=result["passed"],refused=[])
    for group,name,before,after in csv.reader(open(oracle/"mutations.tsv"),delimiter="\t"):
        unit = {"tactic":"position_try","attempts":"position_try","pretty":"position_try","ratio":"ratio",
                "basis":"style_viewport","length":"style_viewport","diagnostic":"lib"}[group]
        original = source([unit])
        assert original.count(before)==1 and before!=after, (name,before)
        mutant = work/(group+"_"+name+".lsrk")
        changed = original.replace(before,after)
        if unit=="lib":
            test_body = source(["types","vendor/num/utf8"])+changed
        elif unit=="position_try":
            test_body = source(["types","words"])+changed
        else:
            test_body = body.replace(original,changed)
            assert test_body!=body
        mutant.write_text(test_body+cases[group])
        result = json.loads(run(laser,"test",mutant,"--json",rejected=True))
        assert result["failed"]>0 and result["arms"]==arms and not result["ok"]
        stage["refused"].append(group+"/"+name)
    print(stage["vectors"],len(stage["refused"]),"mutations refused",flush=True)


def adapter_replay(env):
    # Reuse the oracle to compare the adapter directly, outside the test suites.
    # Exercise the exact same pixel forwarder that the patched module uses.
    examples = work/"integrated/kernel/style/examples"
    examples.mkdir(exist_ok=True)
    shutil.copy(oracle/"harvest.rs",examples)
    shutil.copy(oracle/"adapter/pixel.rs",examples/"pixel.inc")
    text = cargo("integrated","run","-p","exact-kernel-style","--example","harvest",env=env)
    assert text==(oracle/"vectors.txt").read_text(), "Rust overlay vector drift"
    return dict(stderr_outputs=report["setup"]["vectors"]["diagnostic"],
                broken_stream=int(os.name=="posix"), lines=len(text.splitlines()),
                private_pixel_adapter=report["setup"]["vectors"]["length"])


def check():
    global stage
    for d in (abi,work/"stock",work/"integrated",work/"native"):
        if d.exists(): shutil.rmtree(d)
    abi.mkdir(parents=True)
    numeric = ["vendor/num/"+f for f in ["records","decimal","writer","lib","digits","text","utf8"]]
    body = source(numeric+["types","words","position_try","ratio","style_viewport","lib"])
    stage = report["rung1"]
    src = work/"style.lsrk"
    names = re.findall(r"(?m)^(?:pub )?(?:fn|const|record|sum|owner) (\w+)",body)
    assert len(set(names))==len(names), "duplicate K declaration"
    src.write_text(body)
    stage["compiler_sha256"]=hashlib.sha256(Path(laser).read_bytes()).hexdigest()
    stage["sha256"] = hashlib.sha256(body.encode()).hexdigest()
    verify(src,"native64")
    graph = json.loads(run(laser,"check","position_try.lsrk","--json"))
    assert graph["ok"] and graph["modules"]==3
    native = work/"native"
    native.mkdir(exist_ok=True)
    result = json.loads(run(laser,"build","position_try.lsrk","--lean","--release",
                            "--emit-abi",native,"--static-lib",native/"libfallback.a","--json"))
    assert result["ok"] and result["verification_mode"]=="lean4"
    stage["native_imports"] = dict(modules=result["modules"],approved=result["lean_approved"],
                                   residual=result["lean_total"]-result["lean_approved"])
    run(laser,"build",src,"--release","--lean","--emit-abi",abi,
        "--static-lib",abi/"libstyle.a","--json")
    if standalone:
        run(laser,"build",src,"--release","--lean","--target=wasm32","-o",work/"style.wasm","--json")
        return
    assert rust is not None, "set RUST_TREE to the Exact3 source tree"
    stage = report["setup"]
    cases = harvest()
    run("rustc","-O","--edition=2021","--crate-name","laser_style","--crate-type","rlib",
        abi/"style.rs","-Lnative="+str(abi),"-lstatic=style","--out-dir",abi)
    flags = f"-Ldependency={abi} --extern=laser_style={abi}/liblaser_style.rlib"
    env = dict(RUSTFLAGS=flags,RUSTDOCFLAGS=flags)
    if not bench:
        replay(body, cases)
        stage = report["wasm32"]
        verify(src,"wasm32")
        for module in ["style","replay"]:
            wasm = work/(module+".wasm")
            run(laser,"build",work/(module+".lsrk"),"--release","--lean","--target=wasm32","-o",wasm,"--json")
            stage[module+"_bytes"]=wasm.stat().st_size
        stage["tests"]=json.loads(run("node",oracle/"wasm.mjs",work/"replay.wasm"))
        assert len(stage["tests"])==report["rung2"]["passed"]
    stage = report["rung3"]
    overlay(workspace("integrated"),not bench)
    if bench:
        benchmark(work,cargo,env,report)
    else:
        stage["files"] = ["src/position_try.rs","src/ratio.rs","src/style/viewport.rs","src/style.rs (parse_pixel_length)"]
        stage["stock"]=suites(cargo,"stock",None,{})
        stage["parse_calls"]={}
        stage["overlay"]=suites(cargo,"integrated",env,stage["parse_calls"])
        assert stage["stock"]==stage["overlay"]=={"exact-kernel-style":153,"exact-svg-file":30}
        assert all(stage["parse_calls"]["exact-kernel-style"].values())
        assert sum(stage["parse_calls"]["exact-svg-file"].values())>0
        stage["adapter_replay"] = adapter_replay(env)
        print("overlay",stage["overlay"])


if __name__=="__main__":
    try:
        check()
    except Exception as e:
        report["failures"].append(repr(e))
        raise
    finally:
        if not standalone:
            path = Path("baseline.json" if bench else "evidence.json")
            path.write_text(json.dumps(report,indent=2)+"\n")
