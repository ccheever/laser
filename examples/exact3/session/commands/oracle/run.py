"""Build the command handlers and compare against an unmodified Rust session."""
import hashlib
import json
import os
from pathlib import Path
import platform
import shlex
import shutil
import subprocess
import sys
import tempfile
sys.path.append(str(Path(__file__).resolve().parents[2]/"oracle"))
from replay_result import complete
from render import replay

laser=os.environ["LASER"]
target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
mode=sys.argv[1] if len(sys.argv)>1 else "all"
assert mode in ("all","replay","k-only")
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
    for p in Path("vendor").glob("*/*.lsrk"):
        sibling=Path("../..")/p.parent.name
        peer=sibling/("snapshot/007" if p.parent.name=="base" else "shared")/p.name
        if peer.is_file():
            assert p.read_bytes()==peer.read_bytes(),p
        shutil.copyfile(p,dest/p.name)
    source=Path("close.lsrk").read_text()
    impl=dest/"commands.lsrk"
    impl.write_text(source)
    if mode!="replay":
        for arch in ("native64","wasm32"):
            v=json.loads(run(laser,"verify",impl,"--lean","--target="+arch,"--json"))
            assert v["ok"] and v["lean_certify_ok"]
            n=v["lean_approved_sites"]
            report[phase][arch]=dict(approved=n,residual=v["lean_total_sites"]-n)
        run(laser,"build",impl,"--lean","--release","--emit-abi",dest,"--static-lib",dest/"libcommands.a")
        run(laser,"build",impl,"--lean","--release","--target=wasm32","-o",dest/"commands.wasm")
    phase="rung2"
    count=len(vectors.read_text().rstrip("\n").split("\n"))
    if mode=="all":
        from harvest import harvest
        from differential import compare
        assert harvest(run)==vectors.read_text(),"stock command vectors changed"
        print(count,"Rust captures matched",flush=True)
        report[phase].update(compare(run,dest,target,count))
    suite=dest/"replay.lsrk"
    tests=replay()
    program=source+"\n"+tests
    suite.write_text(program)
    stats=complete(json.loads(run(laser,"test",suite,"--json")),suite)
    assert stats["passed"]==tests.count("pub fn test_") and stats["ok"] and not stats["fuel_exhausted"]
    assert set(stats["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    print(stats["passed"],"passed on each of",stats["arms"],flush=True)
    if mode=="replay":
        return
    run(laser,"build",suite,"--lean","--release","--target=wasm32","-o",dest/"replay.wasm")
    n=int(run("node","../checks/oracle/wasm.js",dest/"replay.wasm"))
    assert n==stats["passed"]
    report[phase].update(passed=n,arms=stats["arms"],wasm=n,vectors=count,
                          sha256=hashlib.sha256(vectors.read_bytes()).hexdigest())
    if mode=="k-only":
        return
    rejected=[]
    for seed in Path("oracle/seeds.tsv").read_text().splitlines():
        old,new=seed.split("\t")
        assert source.count(old)==1,seed
        suite.write_text(source.replace(old,new)+"\n"+tests)
        p=subprocess.run([laser,"test",suite,"--json"],text=True,capture_output=True)
        assert p.returncode==1 and complete(json.loads(p.stdout),suite)["failed"],(seed,p.stderr)
        rejected.append(seed)
    report[phase]["rejected"]=rejected
    print(len(rejected),"targeted faults rejected")
    Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")


with tempfile.TemporaryDirectory(prefix="commands_",dir=target) as scratch:
    dest=Path(scratch)
    os.environ.update(TMPDIR=scratch,CARGO_PROFILE_RELEASE_LTO="off",CARGO_NET_OFFLINE="true")
    main()
