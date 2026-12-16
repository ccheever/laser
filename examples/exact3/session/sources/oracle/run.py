"""Rebuild stock vectors in an offline disposable workspace and replay K."""
from concurrent.futures import ThreadPoolExecutor
import csv
import hashlib
import json
import os
from pathlib import Path
import platform
import re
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
if mode not in ("all","bench","compare","integrate","k-only","replay","sweep","portable"):
    sys.exit("use ./check.sh [bench|compare|integrate|k-only|replay|sweep|portable]")
vectors=Path("oracle/vectors.jsonl")
version=subprocess.check_output([laser,"--version"],text=True).strip()
pin=re.search(r"git=([a-f0-9]+)",version)[1]
assert pin==os.environ.get("K_PIN",pin)
target.mkdir(parents=True,exist_ok=True)
report=dict(host=platform.platform(),compiler_pin=pin,laser=version,rust_pin=os.environ["EXACT3_PIN"],
            rustc=subprocess.check_output(["rustc","--version"],text=True).strip())
phase="rung1"


def run(*cmd,cwd=None,reject=False,raw=False):
    line=shlex.join(list(map(str,cmd))).replace(laser,"$LASER")
    line=line.replace(str(dest),"$BUILD").replace(str(target),"$CARGO_TARGET_DIR")
    if not reject:
        report.setdefault(phase,{}).setdefault("commands",[]).append(line)
    p=subprocess.run(cmd,cwd=cwd,capture_output=True,text=True)
    if p.returncode and not reject:
        print((p.stdout+p.stderr)[-3000:],flush=True)
        raise RuntimeError(line)
    if reject:
        assert p.returncode==1 and complete(json.loads(p.stdout),cmd[2])["failed"],line
        return line
    return p if raw else p.stdout


def reference():
    tree=target/"session_measure"
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(Path(os.environ["RUST_TREE"]),tree,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
    examples=tree/"session/examples"
    examples.mkdir(exist_ok=True)
    shutil.copyfile("oracle/manifest.rs",examples/"manifest.rs")
    shutil.copyfile("oracle/fixture.rs",examples/"fixture.rs")
    shutil.copyfile("oracle/reference.rs",examples/"ses_sources.rs")
    actual=run("cargo","run","--release","--offline","--locked","--quiet","-p",
               "exact-session","--example","ses_sources",cwd=tree)
    assert vectors.read_text()==actual,"stock source vectors changed"
    print(len(actual.splitlines()),"source and shift vectors matched Rust",flush=True)
    return tree


def main():
    global phase
    if mode=="sweep":
        from sweep import sweep
        sweep()
        return
    source=stage(dest,mode,report)
    impl=dest/"sources.lsrk"
    impl.write_text(source)
    if mode!="replay":
        for arch in ("native64","wasm32"):
            v=json.loads(run(laser,"verify",impl,"--lean","--target="+arch,"--json"))
            assert v["ok"] and v["lean_certify_ok"]
            n=v["lean_approved_sites"]
            report[phase][arch]=dict(approved=n,residual=v["lean_total_sites"]-n)
        run(laser,"build",impl,"--lean","--release","--emit-abi",dest,"--static-lib",dest/"libsources.a")
        run(laser,"build",impl,"--lean","--release","--target=wasm32","-o",dest/"sources.wasm")
    phase="rung2"
    if mode=="integrate":
        from integration import integration
        phase="rung3"
        integration(run,target,dest,report.setdefault(phase,{}))
        (target/"integration.json").write_text(json.dumps(report,indent=2)+"\n")
        assert report[phase]["matched"]
        return
    if mode in ("all","bench","compare","portable"):
        tree=reference()
    if mode=="bench":
        phase="bench"
        sys.path.insert(0,"../checks/oracle")
        from timing import baseline
        result=baseline(lambda *args:run(*args,raw=True),
            lambda *args:run("cargo",args[0],"--offline","--locked",*args[1:],cwd=tree),
            tree,target,dest,"sources","100000 Shift::range calls across 32 UTF-8 lines")
        report[phase].update(result)
        Path("bench.json").write_text(json.dumps(report,indent=2)+"\n")
        return
    if mode in ("all","compare","portable"):
        from paths import sample
        report.setdefault(phase,{})["path_operations"]=sample(dest,run)
        from differential import compare, overflow
        report[phase]["range_overflow"]=overflow(run,tree,dest)
        report.setdefault(phase,{}).update(compare(run,tree,target,dest))
    if mode=="compare": return
    tests=replay()
    suite=dest/"replay.lsrk"
    suite.write_text(source+"\n"+tests)
    stats=complete(json.loads(run(laser,"test",suite,"--json")),suite)
    assert stats["passed"]==tests.count("pub fn test_") and stats["ok"] and not stats["fuel_exhausted"]
    assert set(stats["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    print(stats["passed"],"passed on each of",stats["arms"],flush=True)
    if mode=="replay":
        return
    run(laser,"build",suite,"--lean","--release","--target=wasm32","-o",dest/"replay.wasm")
    n=int(run("node","../checks/oracle/wasm.js",dest/"replay.wasm"))
    assert n==stats["passed"]
    report[phase].update(passed=n,arms=stats["arms"],wasm=n,vectors=len(vectors.read_text().splitlines()),
                         sha256=hashlib.sha256(vectors.read_bytes()).hexdigest())
    if mode=="k-only":
        return
    from sweep import inputs
    stamp=inputs()
    stamp["results"]=hashlib.sha256(Path("oracle/sweep.tsv").read_bytes()).hexdigest()
    assert stamp==json.loads(Path("oracle/sweep.json").read_text()),"refresh changed mutation inputs with ./check.sh sweep"
    rows=list(csv.DictReader(Path("oracle/sweep.tsv").read_text().splitlines(),delimiter="\t"))
    survivors=[r for r in rows if r["result"]!="refused"]
    assert [(r["file"],r["line"],r["was"],r["became"],r["result"]) for r in survivors]==[
        ("sources/query.lsrk","24","false","true","SURVIVED")]
    report[phase]["sweep"]=dict(command="./check.sh sweep",snapshot="oracle/sweep.json",
                               seeded=len(rows),refused=len(rows)-len(survivors),survivors=survivors)
    rejected=[]
    mutants=[]
    for i,seed in enumerate(Path("oracle/seeds.tsv").read_text().splitlines()):
        old,new=seed.split("\t")
        assert old in source,old
        path=dest/f"mutant_{i}.lsrk"
        path.write_text(source.replace(old,new,1)+"\n"+tests)
        mutants.append((path,seed))
    # The same frozen replay must pass the fast arm before seeding.
    # Fail on a real failed test, never a build, link or loader error.
    def fast(path):
        wasm=path.with_suffix(".dev.wasm")
        build=[laser,"build",str(path),"--lean","--dev","--target=wasm32","-o",str(wasm)]
        check=["node","../checks/oracle/wasm.js",str(wasm)]
        subprocess.run(build,check=True,capture_output=True)
        p=subprocess.run(check,text=True,capture_output=True)
        commands=[shlex.join(c).replace(laser,"$LASER").replace(str(dest),"$BUILD") for c in (build,check)]
        if p.returncode==0:
            assert int(p.stdout)==n
            return commands,None
        failure=re.search(r"Error: (laser_test_ses_\w+) status (\d+) value (\d+)",p.stderr)
        assert failure,p.stderr
        return commands,failure[1]
    commands,failed=fast(suite)
    assert failed is None
    report[phase]["commands"].extend(commands)
    report[phase]["witnesses"]=[]
    def reject(item):
        path,seed=item
        commands,failed=fast(path)
        if not failed:
            commands.append(run(laser,"test",path,"--json",reject=True))
            failed="laser test"
        return commands,seed,failed
    # Cargo and the baseline replay have finished. Keep the report in
    # seed order even if the second isolated test finishes first.
    with ThreadPoolExecutor(max_workers=2) as pool:
        for i,(commands,seed,witness) in enumerate(pool.map(reject,mutants)):
            report[phase]["commands"].extend(commands)
            report[phase]["witnesses"].append(witness)
            rejected.append(seed)
            print("refused",i+1,seed.split("\t")[0],flush=True)
    report[phase]["rejected"]=rejected
    if mode in ("portable","all"):
        (target/"portable.json").write_text(json.dumps(report,indent=2)+"\n")
    if mode=="portable":
        return
    if mode=="all":
        from integration import integration
        phase="rung3"
        integration(run,target,dest,report.setdefault(phase,{}))
    Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
    if mode=="all":
        assert report["rung3"]["matched"],"stock and linked packages differ"


with tempfile.TemporaryDirectory(prefix="src_",dir=target) as scratch:
    dest=Path(scratch)
    os.environ.update(TMPDIR=scratch,CARGO_PROFILE_RELEASE_LTO="off",CARGO_NET_OFFLINE="true")
    main()
