"""Run stock and K writers on isolated paths with private machine registries."""
from concurrent.futures import ThreadPoolExecutor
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
from stage import stage

laser=os.environ["LASER"]
target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
mode=sys.argv[1] if len(sys.argv)>1 else "all"
vectors=Path("oracle/vectors.jsonl")
report=dict(host=platform.platform(),compiler_pin=os.environ["K_PIN"],rust_pin=os.environ["EXACT3_PIN"],
            rustc=subprocess.check_output(["rustc","--version"],text=True).strip())
phase="rung1"


def run(*cmd,cwd=None,env=None,reject=False,raw=False):
    line=shlex.join(list(map(str,cmd))).replace(laser,"$LASER")
    line=line.replace(str(dest),"$BUILD").replace(str(target),"$CARGO_TARGET_DIR")
    if not reject:
        report.setdefault(phase,{}).setdefault("commands",[]).append(line)
    p=subprocess.run(cmd,cwd=cwd,env=env,capture_output=True,text=True)
    if reject:
        assert p.returncode==1 and complete(json.loads(p.stdout),cmd[2])["failed"],line
        return line
    if p.returncode:
        print((p.stdout+p.stderr)[-3000:],flush=True)
        raise RuntimeError(line)
    return p if raw else p.stdout


def reference():
    tree=target/"session_measure"
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(Path(os.environ["RUST_TREE"]),tree,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
    examples=tree/"session/examples"
    examples.mkdir(exist_ok=True)
    from adapter.install import prepare
    prepare(tree)
    shutil.copyfile("oracle/reference.rs",examples/"ses_edit.rs")
    run("cargo","build","--release","--offline","--locked","-p",
        "exact-session","--example","ses_edit",cwd=tree)
    actual=run(target/"release/examples/ses_edit",env={**os.environ,"HOME":str(dest/"stock")})
    assert vectors.read_text()==actual,"stock edit vectors changed"
    print(len(actual.rstrip("\n").split("\n")),"edit vectors matched Rust",flush=True)
    return tree


def main():
    global phase
    source=stage(dest,mode,report)
    impl=dest/"editing.lsrk"
    impl.write_text(source)
    if mode!="replay":
        for arch in ("native64","wasm32"):
            v=json.loads(run(laser,"verify",impl,"--lean","--target="+arch,"--json"))
            assert v["ok"] and v["lean_certify_ok"]
            n=v["lean_approved_sites"]
            report[phase][arch]=dict(approved=n,residual=v["lean_total_sites"]-n)
        run(laser,"build",impl,"--lean","--release","--emit-abi",dest,"--static-lib",dest/"libediting.a")
        run(laser,"build",impl,"--lean","--release","--target=wasm32","-o",dest/"editing.wasm")
    phase="rung2"
    if mode in ("all","bench"):
        tree=reference()
    if mode=="bench":
        phase="bench"
        shutil.copyfile("oracle/adapter/lines.rs",tree/"session/examples/edit_projection.rs")
        sys.path.insert(0,"../checks/oracle")
        from timing import baseline
        result=baseline(lambda *args:run(*args,raw=True),
            lambda *args:run("cargo",args[0],"--offline","--locked",*args[1:],cwd=tree),
            tree,target,dest,"editing","50000 changed_lines edits over eight lines")
        report[phase].update(result)
        Path("bench.json").write_text(json.dumps(report,indent=2)+"\n")
        return
    from attribute import check
    report.setdefault(phase,{})["attributes"]=check(dest,mode,run)
    report[phase]["declarations"]=check(dest,mode,run,"declaration")
    if mode=="all":
        from differential import compare
        report[phase].update(compare(run,tree,target,dest))
        from integrated import exercise
        report[phase]["original_edit_tests"]=exercise(run,tree,dest)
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
    rejected=[]
    mutants=[]
    for i,seed in enumerate(Path("oracle/seeds.tsv").read_text().rstrip("\n").split("\n")):
        old,new=seed.split("\t")
        support,marker,owned=source.partition("// Session edit implementation")
        assert marker and old in owned,old
        path=dest/f"mutant_{i}.lsrk"
        path.write_text(support+marker+owned.replace(old,new,1)+"\n"+tests)
        mutants.append((path,seed))
    def reject(item):
        path,seed=item
        return run(laser,"test",path,"--json",reject=True),seed
    with ThreadPoolExecutor(max_workers=2) as pool:
        for i,(command,seed) in enumerate(pool.map(reject,mutants)):
            report[phase]["commands"].append(command)
            rejected.append(seed)
            print("refused",i+1,seed.split("\t")[0],flush=True)
    report[phase]["rejected"]=rejected
    Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")


with tempfile.TemporaryDirectory(prefix="edit_",dir=target) as scratch:
    dest=Path(scratch)
    os.environ.update(TMPDIR=scratch,CARGO_PROFILE_RELEASE_LTO="off",CARGO_NET_OFFLINE="true")
    main()
