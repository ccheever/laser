import os, json, platform, shlex, shutil, subprocess, sys
from pathlib import Path

env = os.environ
work = Path(env["TMPDIR"]).resolve()
laser = env["LASER"]
mode = sys.argv[1] if len(sys.argv) > 1 else "check"
evidence = dict(compiler_pin=env["K_PIN"], rust_pin=env["EXACT3_PIN"], host=platform.platform())
stage = evidence["rung1"] = dict(commands=[])

def clean(s):
    for k in ("LASER", "TMPDIR", "RUST_TREE", "CARGO_TARGET_DIR", "HOME"):
        if env.get(k):
            s = s.replace(env[k], "$"+k)
    return s

def run(*args, **opts):
    name = clean(shlex.join(list(map(str, args))))
    stage["commands"].append(name)
    print(name[:150], flush=True)
    p = subprocess.run(args, text=True, capture_output=True, **opts)
    if p.returncode:
        raise RuntimeError(clean((p.stdout+p.stderr)[-2500:]))
    return p.stdout

def stage_turn():
    src = Path(env["RUST_TREE"])/"web/src"
    shutil.copyfile(src/"turn_work.rs", work/"turn_work.rs")
    events = (src/"events.rs").read_text()
    i = events.index("pub(crate) fn replace_once(")
    (work/"replace.rs").write_text(events[i:events.index("\n}", i)+2])
    shutil.copyfile("oracle/turn.rs", work/"turn.rs")
def harvest():
    stage_turn()
    run("rustc", "--edition=2021", work/"turn.rs", "-o", work/"turn")
    from stage import oracle
    return run(work/"turn")+oracle(work,run)

from replay import replay

def main():
    global stage
    if mode=="audit":
        from audit_timers import audit
        audit(work,stage,sys.argv[2:] or ["turn_work","clock","wall_time","writer"])
        return
    if mode != "mutant":
        print(run("python3", "../../base/refresh.py", "vendor/base"))
    shutil.copyfile("vendor/base/text.lsrk", work/"text.lsrk")
    src = work/"timers.lsrk"
    src.write_text("\n".join(Path(f+".lsrk").read_text() for f in ["writer", "turn_work", "clock", "wall_time"]))
    if mode not in ("harvest", "mutant", "short", "integrate"):
        for target in ["native64", "wasm32"]:
            result = json.loads(run(laser,"verify",src,"--target="+target,"--lean","--json"))
            assert result["ok"] and result["lean_certify_ok"]
            a = result["lean_approved_sites"]
            stage[target] = dict(approved=a, residual=result["lean_total_sites"]-a)
        run(laser,"build",src,"--release","--lean","--static-lib",work/"libtimers.a","--emit-abi",work)
        run(laser,"build",src,"--release","--lean","--target=wasm32","-o",work/"timers.wasm")
    stage = evidence["rung2"] = dict(commands=[])
    path = Path("oracle/vectors.tsv")
    if mode in ("integrate","short"):
        from integrate import integrate
        stage=evidence["rung3"]=dict(commands=[])
        integrate(work,run,stage,clean,mode=="short")
        return
    if mode=="bench":
        stage_turn()
        shutil.copyfile("oracle/bench.rs",work/"bench.rs")
        shutil.copyfile(Path(env["RUST_TREE"])/"web/src/mutation.js",work/"mutation.js")
        run("rustc","--edition=2021","-O",work/"bench.rs","-L",work,"-lstatic=timers","-o",work/"bench")
        raw=run(work/"bench")
        print(raw)
        lines=[list(map(int,line.split())) for line in raw.splitlines()]
        evidence["workload"]="turn hook insertion in mutation.js, 2000 allocated and compared outputs per arm"
        evidence["bytes_input_output_rust_capacity_k_capacity"]=lines[0]
        evidence["rust_k_ns"]=lines[1:]
        evidence["rustc"]=run("rustc","--version").strip()
        Path("baseline.json").write_text(json.dumps(evidence,indent=2)+"\n")
        return
    if mode=="build": return
    if mode not in ("k", "mutant"):
        evidence["rustc"] = run("rustc","--version").strip()
        vectors = harvest()
        if mode == "harvest": path.write_text(vectors)
        assert path.read_text()==vectors, "Rust answers changed"
    cases = path.read_text()
    test = work/"replay.lsrk"
    test.write_text(src.read_text()+"\n"+replay(cases))
    result = json.loads(run(laser,"test",test,"--json"))
    assert result["ok"] and result["passed"]==len(cases.splitlines())
    stage.update(arms=result["arms"], passed=result["passed"])
    print(result)

main()
if mode=="check":
    Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
