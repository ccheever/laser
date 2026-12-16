"""Build the command handlers and compare against an unmodified Rust session."""
import hashlib
import json
import os
from pathlib import Path
import platform
import shlex

import subprocess
import sys
import tempfile
sys.path.append(str(Path(__file__).resolve().parents[2]/"oracle"))
from replay_result import complete
from render import replay

laser=os.environ["LASER"]
target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
mode=sys.argv[1] if len(sys.argv)>1 else "all"
assert mode in ("all","replay","k-only","sample")
vectors=Path("oracle/vectors.jsonl")
report=dict(host=platform.platform(),compiler_pin=os.environ["K_PIN"],rust_pin=os.environ["EXACT3_PIN"],
            rustc=subprocess.check_output(["rustc","--version"],text=True).strip())
phase="rung1"


def run(*cmd,cwd=None):
    line=shlex.join(list(map(str,cmd))).replace(laser,"$LASER")
    line=line.replace(str(dest),"$BUILD").replace(str(target),"$CARGO_TARGET_DIR")
    report.setdefault(phase,{}).setdefault("commands",[]).append(line)
    p=subprocess.run(cmd,cwd=cwd,capture_output=True,text=True)
    if p.returncode:
        print((p.stdout+p.stderr)[-2300:],flush=True)
        raise RuntimeError(line)
    return p.stdout


def main():
    global phase
    from stage import stage
    source=stage(dest)
    impl=dest/"commands.lsrk"
    impl.write_text(source)
    if mode not in ("replay","sample"):
        for arch in ("native64","wasm32"):
            v=json.loads(run(laser,"verify",impl,"--lean","--target="+arch,"--json"))
            assert v["ok"] and v["lean_certify_ok"]
            n=v["lean_approved_sites"]
            report[phase][arch]=dict(approved=n,residual=v["lean_total_sites"]-n)
        run(laser,"build",impl,"--lean","--release","--emit-abi",dest,"--static-lib",dest/"libcommands.a")
        run(laser,"build",impl,"--lean","--release","--target=wasm32","-o",dest/"commands.wasm")
    phase="rung2"
    count=len(vectors.read_text().rstrip("\n").split("\n"))
    clock=Path("oracle/clock.jsonl")
    count+=len(clock.read_text().rstrip("\n").split("\n"))
    settlement=Path("oracle/settlement.jsonl")
    count+=len(settlement.read_text().rstrip("\n").split("\n"))
    refusal=Path("oracle/refusal.jsonl")
    count+=len(refusal.read_text().rstrip("\n").split("\n"))
    engine=Path("oracle/engine.jsonl")
    count+=len(engine.read_text().rstrip("\n").split("\n"))
    step=Path("oracle/step.jsonl")
    count+=len(step.read_text().splitlines())
    if mode=="all":
        from harvest import harvest,harvest_clock,harvest_settlement,harvest_refusal,harvest_engine,harvest_step
        from differential import compare
        assert harvest(run)==vectors.read_text(),"stock command vectors changed"
        assert harvest_clock(run)==clock.read_text(),"stock clock vectors changed"
        assert harvest_settlement(run)==settlement.read_text(),"stock settlement vectors changed"
        assert harvest_refusal(run)==refusal.read_text(),"stock refusal vectors changed"
        assert harvest_engine(run)==engine.read_text(),"stock turn vectors changed"
        assert harvest_step(run)==step.read_text(),"stock host vectors changed"
        print(count,"Rust captures matched",flush=True)
        report[phase].update(compare(run,dest,target,count))
    suite=dest/"replay.lsrk"
    tests=replay()
    if mode=="sample":
        from seeded import probes
        parts=probes(sys.argv[2])
        assert all(block in tests for block in parts)
        tests="\n".join(parts)
    program=source+"\n"+tests
    suite.write_text(program)
    stats=complete(json.loads(run(laser,"test",suite,"--json")),suite)
    assert stats["passed"]==tests.count("pub fn test_") and stats["ok"] and not stats["fuel_exhausted"]
    assert set(stats["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    print(stats["passed"],"passed on each of",stats["arms"],flush=True)
    if mode in ("replay","sample"):
        return
    run(laser,"build",suite,"--lean","--release","--target=wasm32","-o",dest/"replay.wasm")
    n=int(run("node","../checks/oracle/wasm.js",dest/"replay.wasm"))
    assert n==stats["passed"]
    report[phase].update(passed=n,arms=stats["arms"],wasm=n,vectors=count,
                          sha256=hashlib.sha256(vectors.read_bytes()+clock.read_bytes()+settlement.read_bytes()+refusal.read_bytes()+engine.read_bytes()+step.read_bytes()).hexdigest())
    if mode=="k-only":
        return
    from seeded import check
    check(laser,suite,source,tests,report[phase])
    Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")


with tempfile.TemporaryDirectory(prefix="commands_",dir=target) as scratch:
    dest=Path(scratch)
    os.environ.update(TMPDIR=scratch,CARGO_PROFILE_RELEASE_LTO="off",CARGO_NET_OFFLINE="true")
    main()
