"""Focused build using the lead's providers, workspace and report validation."""
from pathlib import Path
import hashlib, json, os, shutil, sys
import run, maths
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
    for arch in ["native64","wasm32"]:
        c.verify(src,arch)
    if c.standalone:
        return
    c.stage = report["setup"]
    report["rustc"] = c.run("rustc","--version").strip()
    assert report["rustc"].split()[1] == os.environ["RUSTUP_TOOLCHAIN"] and report["rust_pin"]
    stock = prepare("stock")
    with maths.reference(stock):
        example("stock")
    c.stage = report["rung2"]
    replay = work/"replay.lsrk"
    replay.write_text(body+"\n"+run.tests())
    result = json.loads(c.run(c.laser,"test",replay,"--json"))
    assert result["ok"] and result["arms"]==c.arms and result["passed"]>0
    c.stage.update(passed=result["passed"],arms=result["arms"])
    print(result["passed"],result["arms"],flush=True)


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
