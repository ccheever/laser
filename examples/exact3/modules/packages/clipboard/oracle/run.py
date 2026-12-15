"""Replay the unmodified package, then substitute only the clipboard implementation."""
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys
from replay import replay, check_entry
from integration import integrate
from pathlib import Path

root=Path.cwd()
target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
work=target/"clipboard_audit"
work.mkdir(parents=True,exist_ok=True)
tree=work/"exact"
crate=tree/"modules/packages/clipboard"
laser=os.environ["LASER"]
env=dict(os.environ,TMPDIR=str(work))
mode=sys.argv[1:]
if mode not in ([],["build"],["capture"],["integrate"],["bench"],["mutate"]):
    sys.exit("usage: check.sh [bench|build|integrate|mutate|capture]")
if mode==["mutate"]:
    subprocess.run([sys.executable,"-B","oracle/mutate.py"],env=env,check=True)
    shutil.copyfile(target/"clipboard_faults/kmutate.tsv", work/"kmutate.tsv")
    sys.exit()
evidence=dict(compiler_pin=env["K_PIN"],rust_pin=env["EXACT3_PIN"],host=platform.platform(),
              compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest())
def stage(n):
    global data
    data=evidence[n]=dict(commands=[])
def run(*args,cwd=work,fail=False):
    command=shlex.join(map(str,args)).replace(laser,"$LASER").replace(str(work),"$WORK").replace(str(target),"$CARGO_TARGET_DIR")
    data["commands"].append(command)
    r=subprocess.run(args,cwd=cwd,text=True,capture_output=True,env=env)
    if args[:2]==(laser,"test") and r.stdout.strip().startswith("{"):
        report=json.loads(r.stdout)
        if any(e["status"]=="invalidated" for e in report["entries"]) and "--native-timeout-ms" not in args:
            return run(*args,"--native-timeout-ms","3600000",cwd=cwd,fail=fail)
        check_entry(report,args[2],(cwd/args[2]).read_text())
        if fail and r.returncode==1 and report["failed"]:
            return report["failed"]
    if r.returncode or fail:
        sys.exit(command+"\n"+r.stderr[-4000:]+r.stdout[-3000:])
    return r.stdout
def cargo(action,*args,pkg="exact-pkg-clipboard"):
    return run("cargo",action,"--offline","--locked","-p",pkg,*args,cwd=tree)
stage("rung1")
snapshots=Path("../../../base/snapshot")
latest=max((p for p in snapshots.iterdir() if p.name.isdecimal()),key=lambda p:int(p.name))
data["base_snapshot"]={}
for path in sorted(Path("vendor/base").rglob("*.lsrk")):
    ref=latest/path.relative_to("vendor/base")
    assert path.read_bytes()==ref.read_bytes(),f"refresh {path} from {ref}"
    data["base_snapshot"][str(path)]=latest.name
assert data["base_snapshot"]
print("Base",data["base_snapshot"],flush=True)
body="\n".join(Path(f+".lsrk").read_text() for f in Path("order").read_text().split())
body=re.sub('^from .*','',body,flags=re.M).expandtabs(2)
(work/"clipboard.lsrk").write_text(body)
names=re.findall(r"^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)",body,re.M)
assert len(set(names))==len(names)
data["joined_names"]=len(names)
data["source_sha256"]=hashlib.sha256(body.encode()).hexdigest()
data["rustc"]=run("rustc","--version").strip()
assert data["rustc"].startswith("rustc 1.100.1 ")
run(laser,"build","clipboard.lsrk","--lean","--release","--emit-abi",work,"--static-lib","libclipboard.a")
proof=json.loads(run(laser,"verify","clipboard.lsrk","--lean","--json"))
assert proof["ok"] and proof["lean_certify_ok"]
data.update(approved=proof["lean_approved_sites"],residual=proof["lean_total_sites"]-proof["lean_approved_sites"])
print("Lean",data["approved"],"approved",data["residual"],"residual",flush=True)
run(laser,"build","clipboard.lsrk","--target=wasm32","--lean","--release","-o","clipboard.wasm")
if mode==["build"]: sys.exit()
rust=Path(env["RUST_TREE"]).resolve()
if not mode:
    # Two fault workers run beside the main check. Its copies
    # build in separate directories and share only the content cache.
    fault_log=(work/"faults.log").open("w")
    sampler=subprocess.Popen([sys.executable,"-B","oracle/mutate.py","--changed"],env=env,stdout=fault_log,stderr=subprocess.STDOUT)
if tree.exists() and mode in (["capture"],["integrate"]):
    shutil.rmtree(crate)
    shutil.copytree(rust/"modules/packages/clipboard",crate)
    (crate/"src/lib.rs").touch()
elif tree.exists(): shutil.rmtree(tree)
if not tree.exists(): shutil.copytree(rust,tree,symlinks=True,ignore=lambda p,n: [".git","target"] if Path(p)==rust else [])
examples=crate/"examples"
examples.mkdir(exist_ok=True)
if mode==["bench"]:
    shutil.copyfile("oracle/bench.rs",examples/"bench.rs")
    shutil.copyfile(work/"clipboard.rs",examples/"clipboard.rs")
    cargo("rustc","--release","--example","bench","--","-Lnative="+str(work),"-lstatic=clipboard")
    def sample(arm):
        mac=sys.platform=="darwin"
        r=subprocess.run(["time",*(["-l"] if mac else ["-f","%M"]),target/"release/examples/bench",arm],
                         capture_output=True,text=True,check=True,env=env)
        ns,total=map(int,r.stdout.split())
        rss=int(re.search(r"(\d+)\s+maximum resident set size",r.stderr)[1])//1024 if mac else int(r.stderr)
        return [ns,rss,total]
    for arm in ("rust","k"): sample(arm)
    pairs=[{a:sample(a) for a in (["rust","k"] if i%2==0 else ["k","rust"])} for i in range(7)]
    assert len({v[2] for p in pairs for v in p.values()})==1
    raw=dict(workload="CRC-32 IEEE, 8192 x 4096 bytes",units=["ns","peak RSS KiB","checksum"],pairs=pairs)
    print(json.dumps(raw))
    (work/"baseline.json").write_text(json.dumps(raw,indent=2)+"\n")
    sys.exit()
def integration():
    stage("rung3")
    data.update(integrate(rust/"modules/packages/clipboard",crate,work,body,cargo))
if mode==["integrate"]:
    integration()
    sys.exit()
stage("rung2")
shutil.copyfile("oracle/vectors.rs",examples/"vectors.rs")
shutil.copyfile("oracle/host.rs",examples/"host.rs")
raw=cargo("run","-q","--example","vectors")
rows=[json.loads(s) for s in raw.splitlines()]
vectors=Path("oracle/vectors.jsonl")
if mode==["capture"]:
    (work/"vectors.jsonl").write_text(raw)
    print(len(rows),"stock rows")
    sys.exit()
assert vectors.read_text()==raw
tests=list(replay(rows))
private=Path("oracle/private.lsrk").read_text().expandtabs(2)
tests.extend(re.findall(r"pub fn test_.*?(?=pub fn test_|\Z)",private,re.S))
data.update(vectors=len(rows),private=len(tests)-len(rows),vectors_sha256=hashlib.sha256(raw.encode()).hexdigest())
support=Path("oracle/track_test.lsrk").read_text().expandtabs(2)+"\n"
suite=support+"\n".join(tests)
(work/"replay.lsrk").write_text(body+"\n"+suite)
v=json.loads(run(laser,"test","replay.lsrk","--json"))
assert v["ok"] and v["passed"]==len(tests) and set(v["arms"])=={"native-o3","native-asan-ubsan","pilot"}
data.update(arms=v["arms"],passed=v["passed"],refused={})
(work/"wasmtest.lsrk").write_text(body+"\n"+suite.replace("pub fn test_","@export_abi\npub fn test_"))
run(laser,"build","wasmtest.lsrk","--target=wasm32","--lean","--release","--wasm-ld-arg","-z","--wasm-ld-arg","stack-size=1048576","-o","test.wasm")
shutil.copyfile("oracle/wasm.js",work/"wasm.js")
data["wasm_passed"]=int(run("node","wasm.js"))
assert data["wasm_passed"]==len(tests)
for mutation in Path("oracle/mutations").read_text().splitlines():
    key,old,new=mutation.split("\t")
    assert old in body
    print("Checking mutation",key,old,flush=True)
    chosen="\n".join(t for t in tests if "test_clip_"+key+"_" in t)
    assert chosen
    if key in ("tracker","path"): chosen=support+chosen
    (work/"mutant.lsrk").write_text(body.replace(old,new,1)+"\n"+chosen)
    data["refused"][old]=run(laser,"test","mutant.lsrk","--json",fail=True)
print(len(tests),"replays,",len(data["refused"]),"mutations refused",flush=True)
if not mode:
    shutil.copyfile("oracle/generated.rs", examples/"generated.rs")
    shutil.copyfile(work/"clipboard.rs",examples/"clipboard.rs")
    cargo("rustc","--release","--example","generated","--","-Lnative="+str(work),"-lstatic=clipboard")
    generated=json.loads(run(target/"release/examples/generated"))
    assert min(generated[k] for k in ("html","plain","invalid_utf8","crc","png","path_pairs"))>=1_000_000
    assert generated["png_accepted"]+generated["png_refused"]==generated["png"]
    assert min(generated["png_accepted"],generated["png_refused"])>0
    data["generated"]=generated
    print("Generated",generated,flush=True)
    integration()
    print("Checking independent fault samples",flush=True)
    assert sampler.wait()==0, (work/"faults.log").read_text()[-2000:]
    fault_log.close()
    shutil.copyfile(target/"clipboard_faults/kmutate.tsv", work/"kmutate.tsv")
    outcomes=(work/"kmutate.tsv").read_text().splitlines()[1:]
    assert outcomes and all(r.split("\t")[5] in ("refused","SURVIVED") for r in outcomes)
    refused=sum(r.split("\t")[5]=="refused" for r in outcomes)
    samples=json.loads((target/"clipboard_faults/samples.json").read_text())
    assert set(samples["by_file"])=={p.name for p in Path(".").glob("*.lsrk")}
    evidence["rung2"]["kmutate"]=dict(command="python3 -B oracle/mutate.py --changed",seed=1,max_per_file=40,**samples,
        refused=refused,equivalent=len(outcomes)-refused,seeded=len(outcomes),files=sorted(p.name for p in Path(".").glob("*.lsrk")))
    (work/"pending.json").write_text(json.dumps(evidence,indent=2)+"\n")
    print("kmutate",refused,"refused,",len(outcomes)-refused,"equivalent",flush=True)
