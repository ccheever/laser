import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys
from render import replay,live

env = os.environ
root = Path.cwd()
tree = Path(env["RUST_TREE"]).resolve()
build = Path(env["CARGO_TARGET_DIR"]).resolve() / "hosting"
build.mkdir(exist_ok=True, parents=True)
laser = env["LASER"]
mode = sys.argv[1] if len(sys.argv) > 1 else "all"
evidence = dict(host=platform.platform(), rust_pin=env["EXACT3_PIN"],
                rustc=subprocess.check_output(["rustc","--version"], text=True).strip(),
                compiler=subprocess.check_output([laser,"--version"], text=True).strip())
evidence["compiler_pin"] = re.search("git=([0-9a-f]+)",evidence["compiler"])[1]
assert evidence["compiler_pin"] == env["K_PIN"]
commands = []


def run(*args, cwd=build, fail=False):
    command = " ".join(map(str,args)).replace(laser,"$LASER").replace(str(root),"$GROUP").replace(str(build),"$BUILD")
    commands.append(command)
    print(command, flush=True)
    p = subprocess.run(args, cwd=cwd, capture_output=True, text=True)
    if (p.returncode != 0) != fail:
        log=build/"failed-command.log"
        log.write_text(command+"\n"+p.stdout+"\n"+p.stderr)
        names=[]
        try:
            data=json.loads(p.stdout)
            names=[t["name"] for entry in data.get("entries",[]) for t in entry["tests"]
                   if t["status"] in ("failed","invalidated")]
        except (ValueError,KeyError,AttributeError):
            pass
        raise RuntimeError("\n".join([command,*names,"Full log "+str(log),(p.stdout+p.stderr)[-4000:]]))
    return p.stdout


def assemble():
    from providers import stage
    stage(build)
    chunks = []
    shutil.copy("../types.lsrk", build)
    order=Path("sources.order").read_text().split()
    assert {str(p) for p in Path("vendor/base").glob("*.lsrk")}=={p for p in order if p.startswith("vendor/base/")}
    for path in order:
        if path.startswith("vendor/"):
            snapshot=sorted(Path("../../base/snapshot").glob("[0-9]*"))[-1]
            assert Path(path).read_bytes()==(snapshot/Path(path).name).read_bytes()
            print(path,"matches snapshot",snapshot.name,flush=True)
            evidence["base"]=snapshot.name
            shutil.copy(path,build)
        else:
            chunks.append(Path(path).read_text())
    return "\n".join(chunks)


def verify(source):
    stage = evidence["rung1"] = dict(commands=commands,source_sha256=hashlib.sha256(source.encode()).hexdigest())
    (build/"hosting.lsrk").write_text(source)
    for target in ("native64","wasm32"):
        v = json.loads(run(laser,"verify","hosting.lsrk","--lean","--target="+target,"--json"))
        assert v["ok"] and v["lean_certify_ok"]
        n = v["lean_approved_sites"]
        stage[target] = dict(approved=n,residual=v["lean_total_sites"]-n)
    run(laser,"build","hosting.lsrk","--release","--lean","--emit-abi",".","--static-lib","libhosting.a")
    run(laser,"build","hosting.lsrk","--release","--lean","--target=wasm32","-o","hosting.wasm")


def test(code, negative=False):
    (build/"suite.lsrk").write_text(code)
    data=json.loads(run(laser,"test","suite.lsrk","--json","--pilot-fuel","200000000",fail=negative))
    assert data["test_report_version"]==2 and not data["entry_errors"]
    assert [(e["path"],e["status"]) for e in data["entries"]]==[("suite.lsrk","complete")]
    if negative:
        assert data["failed"] and not data["entry_errors"] and not data["fuel_exhausted"]
        return [t["name"] for t in data["entries"][0]["tests"] if t["status"]=="failed"]
    assert data["ok"] and len(data["entries"])==1 and data["entries"][0]["status"]=="complete"
    assert data["passed"]==code.count("pub fn test_ses_")
    assert set(data["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    return data


def suite(code):
    from mutations import verify as check_samples
    stage=evidence["rung2"]=dict(commands=commands,rejected=[],mutations=check_samples())
    shutil.copy("oracle/candidate.rs",build)
    shutil.copy(tree/"session/src/hosts/replay.rs",build/"reference.rs")
    run("rustc","--edition=2021","candidate.rs")
    vectors=run("./candidate")
    assert vectors==Path("oracle/candidate.tsv").read_text()
    stage["live_cases"]=live().count("pub fn test_ses_")
    stage["candidate_traces"]=len(vectors.splitlines())
    from generated import generate
    from probe import probe
    stage["generated"]=generate(run,build,tree)
    stage["bypass_rejected"]=probe(run,build)
    data=test(code)
    stage.update(passed=data["passed"],arms=data["arms"])
    run(laser,"build","suite.lsrk","--release","--lean","--target=wasm32","-o","suite.wasm")
    stage["wasm"]=int(run("node",root/"oracle/wasm.js","suite.wasm"))
    assert stage["wasm"]==data["passed"]
    for row in Path("oracle/seeds.tsv").read_text().splitlines():
        label, old, new=row.split("\t")
        assert code.count(old)==1, label
        witnesses=test(code.replace(old,new),True)
        assert witnesses,label
        stage.setdefault("fault_witnesses",{})[label]=witnesses
        print("refused",label,*witnesses,flush=True)
        stage["rejected"].append(label)


def finish():
    from audit import audit
    evidence["rung3"]["overlay"]=audit(build/"tree",build)
    from live import render
    fresh=render((build/"live.tsv").read_text())
    observed=evidence["rung3"]["live"]
    observed["unique_cases"]=fresh.count("pub fn test_ses_")
    observed["matches_committed"]=fresh==live()
    if fresh!=live():
        observed["fresh_replay"]=test(source+"\n"+fresh)["passed"]
    evidence["integrated"]=compare(evidence["stock"],evidence["rung3"])
    from integration import regression_gate
    evidence["no_regressions"]=regression_gate(evidence["stock"],evidence["rung3"])
    record()
    if not evidence["no_regressions"]:
        sys.exit("Linked failures or missing tests. See evidence.json for both inventories and failure lists.")
    print("no new failures, integrated =",evidence["integrated"])


def record():
    Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")


source=assemble()
if mode=="sweep":
    sys.exit(subprocess.call(["python3","-B","oracle/sweep.py",*sys.argv[2:]]))
if mode=="generated":
    from generated import generate
    print(generate(run,build,tree,1000))
    sys.exit()
if mode=="mutant":
    test(source+"\n"+replay())
    sys.exit()
verify(source)
if mode=="library": sys.exit()
if mode=="bench":
    from bench import benchmark
    result=json.dumps(benchmark(run,tree,build),indent=2)+"\n"
    print(result)
    Path("bench.json").write_text(result)
    sys.exit()
commands=[]
from harvest import prepare, harvest
from integration import suite as packages, compare
if mode=="all":
    work=prepare(tree,build)
    vectors=harvest(work,build)
    assert vectors==Path("oracle/journal.tsv").read_text()
    evidence["oracle"]=dict(command="cargo test --offline --locked -p exact-session --lib hosts::hosting_vectors",
                            journal_vectors=len(vectors.splitlines()))
elif mode!="portable":
    sys.exit("usage: ./check.sh [portable|library|bench|sweep]")
suite(source+"\n"+replay())
evidence["rung2"]["journal_vectors"]=len(Path("oracle/journal.tsv").read_text().splitlines())
evidence["rung2"]["vector_sha256"]=hashlib.sha256(replay().encode()).hexdigest()
if mode=="portable":
    (build/"portable.json").write_text(json.dumps(evidence,indent=2)+"\n")
    print("portable",evidence["rung2"]["passed"])
else:
    record()
    evidence["stock"]=packages(work,build,{},False)
    record()
    evidence["rung3"]=packages(work,build,{},True)
    record()
    from bypass import check
    evidence["bypass"]=check(work,build)
    finish()
