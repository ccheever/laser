import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys
from render import replay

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
        raise RuntimeError(command+"\n"+(p.stdout+p.stderr)[-4000:])
    return p.stdout


def assemble():
    chunks = []
    shutil.copy("../types.lsrk", build)
    for path in Path("sources.order").read_text().split():
        if path.startswith("vendor/"):
            snapshot=sorted(Path("../../base/snapshot").glob("[0-9]*"))[-1]
            assert Path(path).read_bytes()==(snapshot/Path(path).name).read_bytes()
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
    if negative:
        assert data["failed"] and not data["entry_errors"] and not data["fuel_exhausted"]
        return
    assert data["ok"] and len(data["entries"])==1 and data["entries"][0]["status"]=="complete"
    assert data["passed"]==code.count("pub fn test_ses_")
    assert set(data["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    return data


def suite(code):
    stage=evidence["rung2"]=dict(commands=commands,rejected=[])
    shutil.copy("oracle/candidate.rs",build)
    shutil.copy(tree/"session/src/hosts/replay.rs",build/"reference.rs")
    run("rustc","--edition=2021","candidate.rs")
    vectors=run("./candidate")
    assert vectors==Path("oracle/candidate.tsv").read_text()
    stage["candidate_traces"]=len(vectors.splitlines())
    data=test(code)
    stage.update(passed=data["passed"],arms=data["arms"])
    run(laser,"build","suite.lsrk","--release","--lean","--target=wasm32","-o","suite.wasm")
    stage["wasm"]=int(run("node",root/"oracle/wasm.js","suite.wasm"))
    assert stage["wasm"]==data["passed"]
    for row in Path("oracle/seeds.tsv").read_text().splitlines():
        label, old, new=row.split("\t")
        assert code.count(old)==1, label
        test(code.replace(old,new),True)
        stage["rejected"].append(label)


source=assemble()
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
suite(source+"\n"+replay())
Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
