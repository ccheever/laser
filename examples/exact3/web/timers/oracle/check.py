"""Rebuild the timers group and check the actual private Rust entry points."""
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import hashlib
import json
import os
import platform
import re
import shlex
import shutil
import subprocess
import sys

from replay import replay

env = os.environ
work = Path(env["TMPDIR"]).resolve()
laser = env["LASER"]
mode = sys.argv[1] if len(sys.argv)>1 else "check"
evidence = dict(compiler_pin=env["K_PIN"], rust_pin=env["EXACT3_PIN"], host=platform.platform())
stage = evidence["rung1"] = dict(commands=[])
parts = ["turn_work","clock","wall_time","writer"]


def clean(s):
    s=s.replace(str(Path.cwd()),"$GROUP")
    for key in ("LASER","TMPDIR","RUST_TREE","CARGO_TARGET_DIR","HOME"):
        if env.get(key):
            s = s.replace(env[key],"$"+key)
    return s


def run(*args, **opts):
    name = clean(shlex.join(list(map(str,args))))
    stage["commands"].append(name)
    print(name[:160],flush=True)
    p = subprocess.run(args,text=True,capture_output=True,**opts)
    if p.returncode:
        raise RuntimeError(clean((p.stdout+p.stderr)[-4000:]))
    return p.stdout


def build():
    refresh=run("python3","../../base/refresh.py","vendor/base")
    print(refresh)
    stage["base"]=clean(refresh.strip().splitlines()[-1])
    for module in Path("vendor/base").glob("*.lsrk"):
        shutil.copyfile(module,work/module.name)
    src = work/"timers.lsrk"
    src.write_text("\n".join(Path(f).read_text() for f in Path("order").read_text().splitlines()))
    names=Counter(re.findall(r"(?m)^(?:pub )?(?:fn|const|record|sum|owner) +([A-Za-z_][A-Za-z_0-9]*)",src.read_text()))
    duplicates=[name for name,n in names.items() if n>1]
    if duplicates: raise ValueError(f"Duplicate timer declarations {duplicates}")
    stage["declarations"]=len(names)
    stage["sha256"] = hashlib.sha256(src.read_bytes()).hexdigest()
    for target in ["native64","wasm32"]:
        result = json.loads(run(laser,"verify",src,"--target="+target,"--lean","--json"))
        assert result["ok"] and result["lean_certify_ok"] and result["verification_mode"]=="lean4"
        a = result["lean_approved_sites"]
        stage[target] = dict(approved=a,residual=result["lean_total_sites"]-a)
        args = (["--target=wasm32","-o",work/"timers.wasm"] if target=="wasm32"
                else ["--static-lib",work/"libtimers.a","--emit-abi",work])
        log = run(laser,"build",src,"--release","--lean",*args)
        a,t = map(int,re.search(r"LEAN (\d+)/(\d+)",log).groups())
        stage[target]["graph"]=dict(approved=a,residual=t-a)
    return src


def stage_turn():
    src = Path(env["RUST_TREE"])/"web/src"
    shutil.copyfile(src/"turn_work.rs",work/"turn_work.rs")
    events = (src/"events.rs").read_text()
    i = events.index("pub(crate) fn replace_once(")
    (work/"replace.rs").write_text(events[i:events.index("\n}",i)+2])


def harvest():
    from stage import oracle
    stage_turn()
    shutil.copyfile("oracle/turn.rs",work/"turn.rs")
    run("rustc","--edition=2021",work/"turn.rs","-o",work/"turn")
    return run(work/"turn")+oracle(work,run)


def bench():
    stage_turn()
    shutil.copyfile("oracle/bench.rs",work/"bench.rs")
    shutil.copyfile(Path(env["RUST_TREE"])/"web/src/mutation.js",work/"mutation.js")
    run("rustc","--edition=2021","-O",work/"bench.rs","-L",work,"-lstatic=timers","-o",work/"bench")
    raw = run(work/"bench")
    print(raw)
    lines = [list(map(int,line.split())) for line in raw.splitlines()]
    evidence["workload"]="turn hook insertion in mutation.js, 2000 allocated and compared outputs per arm"
    evidence["bytes_input_output_rust_capacity_k_capacity"]=lines[0]
    evidence["rust_k_ns"]=lines[1:]
    evidence["rustc"]=run("rustc","--version").strip()
    Path("baseline.json").write_text(json.dumps(evidence,indent=2)+"\n")


def native_environment():
    # Only laser test invokes a native linker. Probe the same driver option
    # before choosing the SDK linker on a Mac with incompatible ld64.lld.
    if sys.platform!="darwin":
        return env
    clang=shutil.which("clang")
    args=[clang,"-x","c","-fuse-ld=lld","-","-o",work/"link-probe"]
    stage["commands"].append(clean(shlex.join(list(map(str,args)))))
    probe=subprocess.run(args,input="int main(void){return 0;}",text=True,capture_output=True)
    if not probe.returncode:
        stage["native_linker"]="lld"
        return env
    stage["lld_error"]=clean(probe.stderr[-1200:])
    stage["native_linker"]="clang default via oracle/native_link.py"
    driver=work/"native-driver"
    driver.mkdir(exist_ok=True)
    shutil.copyfile("oracle/native_link.py",driver/"clang")
    (driver/"clang").chmod(0o755)
    return dict(env,TIMER_CLANG=clang,PATH=str(driver)+os.pathsep+env["PATH"])


def differential(src):
    path=Path("oracle/vectors.tsv")
    if mode in ("check","harvest"):
        vectors=harvest()
        if mode=="harvest":
            path.write_text(vectors)
        assert path.read_text()==vectors, "Rust answers changed"
    cases=path.read_text()
    stage["vectors"]=dict(Counter(line.split("\t")[0] for line in cases.splitlines()))
    stage["sha256"]=hashlib.sha256(path.read_bytes()).hexdigest()
    test=work/"replay.lsrk"
    test.write_text(src.read_text()+"\n"+replay(cases))
    stage["wasm"]=json.loads(run("node","oracle/wasm.mjs",work/"timers.wasm"))
    assert stage["wasm"]["calls"]==len(cases.splitlines())
    result=json.loads(run(laser,"test",test,"--native-timeout-ms","3600000","--json",env=native_environment()))
    assert result["test_report_version"]==2 and not result["entry_errors"]
    entry,=result["entries"]
    assert Path(entry["path"]).resolve()==test.resolve() and entry["status"]=="complete"
    assert len(entry["tests"])==len(cases.splitlines())
    assert all(t["status"]=="passed" for t in entry["tests"])
    stage["report_version"]=result["test_report_version"]
    stage["entry"]=dict(path=clean(entry["path"]),status=entry["status"],tests=len(entry["tests"]))
    assert result["ok"] and result["passed"]==len(cases.splitlines())
    assert result["arms"]==["native-o3","native-asan-ubsan","pilot"]
    assert result["fuel_exhausted"]==0
    stage.update(arms=result["arms"],passed=result["passed"],fuel_exhausted=result["fuel_exhausted"])
    print({k:v for k,v in result.items() if k!='entries'},flush=True)


def main():
    global stage
    from audit_timers import audit
    from seeds import seeds
    from stage import generated
    from integrate import integrate
    if mode=="audit":
        chosen=sys.argv[2:] or parts
        audit(work,stage,chosen)
        result=dict(compiler_pin=env["K_PIN"],mutations=stage)
        (work/("sweep-"+"-".join(chosen)+".json")).write_text(json.dumps(result,indent=2)+"\n")
        return
    if mode=="seeds":
        seeds(work,stage,clean)
        (work/"seeds.json").write_text(json.dumps(stage,indent=2))
        return
    if mode not in ("check","bench","k","build","harvest","integrate","generated"):
        raise SystemExit("usage: check.sh [check|bench|k|build|harvest|audit|seeds|integrate|generated]")
    src=build()
    if mode=="build": return
    stage=evidence["rung2"]=dict(commands=[])
    if mode=="bench": return bench()
    if mode!="k":
        evidence["rustc"]=run("rustc","--version").strip()
        channel=re.search(r'channel = "(.*?)"',(Path(env["RUST_TREE"])/"rust-toolchain.toml").read_text())[1]
        assert evidence["rustc"].split()[1]==channel
    if mode in ("check","k","harvest"):
        differential(src)
        if mode=="k":
            (work/"replayed.json").write_text(json.dumps(evidence,indent=2))
            return
        if mode=="harvest": return
    if mode in ("check","generated"):
        stage["generated"]=generated(work,run)
        (work/"generation.json").write_text(json.dumps(stage,indent=2))
        if mode=="generated": return
    def mutations(record):
        seeds(work,record,clean)
        audit(work,record,parts,reuse=True)
    with ThreadPoolExecutor(max_workers=1) as pool:
        pending=None
        if mode=="check":
            record=stage["mutations"]=dict(commands=[])
            if env.get("TIMER_JOBS")=="1":
                # One isolated wasm worker can run alongside Cargo and the matrix.
                pending=pool.submit(mutations,record)
            else:
                mutations(record)
        stage=evidence["rung3"]=dict(commands=[])
        integrate(work,run,stage,clean)
        if pending: pending.result()
    if any(stage[key]["exit"] for key in ("assigned","exact-web-routes-check","exact-static-web")):
        raise SystemExit("Integration failed. See oracle/failures and evidence.json.")


try:
    main()
except Exception as error:
    evidence["failure"]=clean(str(error) or repr(error))
    raise
finally:
    if mode=="check":
        Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
