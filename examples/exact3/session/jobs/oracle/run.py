"""Compare the worker registry and the paint queue with the pinned session."""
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
from stage import stage

laser=os.environ["LASER"]
target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
mode=sys.argv[1] if len(sys.argv)>1 else "all"
vectors=Path("oracle/vectors.jsonl")
report=dict(host=platform.platform(),compiler_pin=os.environ["K_PIN"],rust_pin=os.environ["EXACT3_PIN"],
            rustc=subprocess.check_output(["rustc","--version"],text=True).strip())
phase="rung1"


def run(*cmd,cwd=None,env=None,reject=False,raw=False,allow_failure=False):
    line=shlex.join(list(map(str,cmd))).replace(laser,"$LASER")
    line=line.replace("/usr/bin/time","time").replace(str(dest),"$BUILD").replace(str(target),"$CARGO_TARGET_DIR")
    if not reject:
        report.setdefault(phase,{}).setdefault("commands",[]).append(line)
    p=subprocess.run(cmd,cwd=cwd,env=env,capture_output=True,text=True)
    if reject:
        assert p.returncode==1 and complete(json.loads(p.stdout),cmd[2])["failed"],line
        return line
    if p.returncode and not allow_failure:
        (target/"jobs-last-error.log").write_text(p.stdout+p.stderr)
        print((p.stdout+p.stderr)[-3000:],flush=True)
        raise RuntimeError(line)
    return p if raw else p.stdout


def reference():
    from harvest import prepare
    tree=prepare(target,dest)
    run("cargo","rustc","--offline","--locked","-p",
        "exact-session","--example","ses_jobs","--",f"-Lnative={dest}","-lstatic=jobs",cwd=tree)
    actual=run(target/"debug/examples/ses_jobs")
    if actual!=vectors.read_text():
        (target/"actual-vectors.jsonl").write_text(actual)
        raise AssertionError("stock job vectors changed")
    good,bad,hits,style,token,refused,found,missing,role_bytes=map(int,run(target/"debug/examples/ses_jobs","generated").split())
    assert good==1_000_000 and bad and hits
    assert style+token+refused==found+missing==1_000_000 and min(style,token,refused,found,missing,role_bytes)>0
    report[phase]["records"]=dict(style=style,token=token,refused=refused,seed="0x70b5")
    report[phase]["manifest"]=dict(found=found,missing=missing,role_bytes=role_bytes,seed="0x70b5")
    print("Record and manifest comparisons",report[phase]["records"],report[phase]["manifest"],flush=True)
    report[phase]["forma"]=dict(resolutions=good,refused_designs=bad,hits=hits,seed="0x70b5")
    from harvest import restore
    restore(tree)
    report[phase]["stock_vectors"]=len(actual.splitlines())
    print(len(actual.splitlines()),"job vectors matched Rust",flush=True)
    return tree


def main():
    global phase
    source=stage(dest,mode,report)
    impl=dest/"jobs.lsrk"
    impl.write_text(source)
    if mode!="replay":
        for arch in ("native64","wasm32"):
            v=json.loads(run(laser,"verify",impl,"--lean","--target="+arch,"--json"))
            assert v["ok"] and v["lean_certify_ok"]
            n=v["lean_approved_sites"]
            report[phase][arch]=dict(approved=n,residual=v["lean_total_sites"]-n)
        run(laser,"build",impl,"--lean","--release","--emit-abi",dest,"--static-lib",dest/"libjobs.a")
        run(laser,"build",impl,"--lean","--release","--target=wasm32","-o",dest/"jobs.wasm")
    phase="rung2"
    if mode=="all":
        report.setdefault(phase,{})
        tree=reference()
    if mode=="bench":
        phase="bench"
        from differential import bench
        report.setdefault(phase,{}).update(bench(run,dest))
        Path("bench.json").write_text(json.dumps(report,indent=2)+"\n")
        return
    if mode in ("all","portable"):
        from differential import compare
        import shutil
        probe=dest/"probe_build"
        probe.mkdir()
        for name in ("libjobs.a","jobs.rs"):
            shutil.copyfile(dest/name,probe/name)
        report[phase].update(compare(run,probe))
    tests=replay()
    suite=dest/"replay.lsrk"
    suite.write_text(source+"\n"+tests)
    stats=complete(json.loads(run(laser,"test",suite,"--json")),suite)
    assert stats["passed"]==tests.count("pub fn test_") and stats["ok"] and not stats["fuel_exhausted"],stats
    assert set(stats["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    print(stats["passed"],"passed on each of",stats["arms"],flush=True)
    if mode=="replay":
        return
    run(laser,"build",suite,"--lean","--release","--target=wasm32","-o",dest/"replay.wasm")
    n=int(run("node","../checks/oracle/wasm.js",dest/"replay.wasm"))
    assert n==stats["passed"]
    report[phase].update(passed=n,arms=stats["arms"],wasm=n,vectors=len(vectors.read_text().rstrip("\n").split("\n")),
                         sha256=hashlib.sha256(vectors.read_bytes()).hexdigest())
    if mode=="k-only":
        return
    from sweep import sweep
    from seeded import check
    report[phase]["sweeps"]={n:sweep(n) for n in ("workers","registry","ingress","declarations","payloads","records","manifest","schema")}
    report[phase]["seeded"]=check()
    report[phase]["rejected"]=report[phase]["seeded"].pop("refused")
    if mode=="all":
        phase="rung3"
        from integrated import integrated
        try:
            ok=integrated(run,tree,dest,report.setdefault(phase,{}))
        finally:
            Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
        assert ok,"stock and adapter differ"
    else:
        (target/"jobs-portable.json").write_text(json.dumps(report,indent=2)+"\n")


with tempfile.TemporaryDirectory(prefix="jobs_",dir=target) as scratch:
    dest=Path(scratch)
    os.environ.update(TMPDIR=scratch,CARGO_PROFILE_RELEASE_LTO="off",CARGO_NET_OFFLINE="true",CARGO_PROFILE_DEV_DEBUG="0",CARGO_PROFILE_TEST_DEBUG="0")
    main()
