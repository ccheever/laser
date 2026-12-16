"""Focused build using the lead's providers, workspace and report validation."""
from pathlib import Path
import hashlib, json, os, shutil, sys
import run, maths, integration, benchmark
import check as c
from snapshot import validate

group = Path("shapes")
here = group/"oracle"
report = c.report
c.work = c.target/"ks-shapes"
work = c.work
abi = work/"abi"


def prepare(folder):
    dest = work/folder
    if dest.exists():
        shutil.rmtree(dest)
    w = c.workspace(folder)
    ex = w/"kernel/style/examples"
    ex.mkdir(exist_ok=True)
    with (ex.parent/"Cargo.toml").open("a") as out:
        out.write('\n[dev-dependencies]\nlibm = "=0.2.16"\nserde = { version = "1.0", features = ["derive"] }\nserde_json = "1.0"\n')
    shutil.copy(here/"cases.txt",ex/"shapes_cases.inc")
    shutil.copy(here/"examples.rs",ex/"shapes.rs")
    return w


def example(folder, env=None):
    text = c.cargo(folder,"run","-p","exact-kernel-style","--example","shapes",env=env)
    if folder=="stock":
        text,platform = text.split("platform ")
        c.stage["platform"] = [maths.metrics(s) for s in platform.split("|")]
    assert text == (here/"vectors.txt").read_text(), f"{folder} shape vector drift"
    c.stage["vectors"] = len(text.splitlines())
    c.stage["sha256"] = hashlib.sha256(text.encode()).hexdigest()
    print(folder,c.stage["vectors"],"vectors",flush=True)


def check():
    work.mkdir(parents=True,exist_ok=True)
    report["compiler_pin"] = c.run("git","rev-parse","--verify",os.environ["K_PIN"]+"^{commit}").strip()
    c.stage["base"] = validate()
    src = work/"shapes.lsrk"
    body = run.code()
    c.declared(body)
    src.write_text(body)
    c.stage = report["rung1"]
    c.stage["sha256"] = hashlib.sha256(body.encode()).hexdigest()
    c.stage["compiler_sha256"] = hashlib.sha256(Path(c.laser).read_bytes()).hexdigest()
    for arch in ["native64","wasm32"]:
        c.verify(src,arch)
    if abi.exists():
        shutil.rmtree(abi)
    abi.mkdir()
    c.run(c.laser,"build",src,"--release","--lean","--emit-abi",abi,"--static-lib",abi/"libshapes.a","--json")
    wasm = work/"shapes.wasm"
    c.run(c.laser,"build",src,"--release","--lean","--target=wasm32","-o",wasm,"--json")
    report["wasm32"]["module_bytes"] = wasm.stat().st_size
    if c.standalone:
        return
    c.stage = report["setup"]
    report["rustc"] = c.run("rustc","--version").strip()
    assert report["rustc"].split()[1] == os.environ["RUSTUP_TOOLCHAIN"] and report["rust_pin"]
    if not c.bench:
        c.bypass.instrument(abi/"shapes.rs")
    c.run("rustc","-O","--edition=2021","--crate-name","laser_style","--crate-type","rlib",
          abi/"shapes.rs","-Lnative="+str(abi),"-lstatic=shapes","--out-dir",abi)
    env = integration.flags(abi)
    report["setup"]["rust_inputs"] = {
        str(path):hashlib.sha256((c.rust/path).read_bytes()).hexdigest()
        for path in (Path("kernel/style/src")/rel for rel in ("corner.rs","corner/tests.rs","shape.rs","clip.rs"))
    }
    stock = prepare("stock")
    if c.bench:
        benchmark.measure(sys.modules[__name__],env)
        return
    with maths.reference(stock):
        example("stock")
        maths.generated(c.cargo,stock/"kernel/style/examples",c.stage,env)
    c.stage = report["rung2"]
    replay = work/"replay.lsrk"
    replay.write_text(body+"\n"+run.tests())
    result = json.loads(c.run(c.laser,"test",replay,"--json"))
    assert result["ok"] and result["arms"]==c.arms and result["passed"]>0
    c.stage.update(passed=result["passed"],arms=result["arms"])
    print(result["passed"],result["arms"],flush=True)
    c.stage = report["wasm32"]
    wasm = work/"replay.wasm"
    c.run(c.laser,"build",replay,"--release","--lean","--target=wasm32","-o",wasm,"--json")
    c.stage["tests"] = json.loads(c.run("node","oracle/wasm.mjs",wasm))
    assert len(c.stage["tests"])==result["passed"]
    c.stage = report["rung1"]
    # Check symbol resolution and type compatibility with all landed modules.
    joined = c.production(c.prepare(work,{},False))
    c.declared(joined)
    candidate = work/"style_join.lsrk"
    candidate.write_text(joined)
    result = json.loads(c.run(c.laser,"check",candidate,"--json"))
    assert result["ok"]
    c.stage["style_join"] = dict(sha256=hashlib.sha256(joined.encode()).hexdigest(),ok=result["ok"])
    integration.compare(sys.modules[__name__])
    import sweep
    c.stage = report["rung2"]
    c.stage.update(sweep.validate(report["compiler_pin"]))
    report["group_rung3"]=True


if __name__=="__main__":
    try:
        check()
    except Exception as exc:
        report["failures"].append(repr(exc))
        raise
    finally:
        if not c.standalone:
            path = group/("baseline.json" if c.bench else "evidence.json")
            path.write_text(json.dumps(report,indent=2)+"\n")
