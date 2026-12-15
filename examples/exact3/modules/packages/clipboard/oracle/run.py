import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path

root=Path.cwd()
target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
work=target/"clipboard_audit"
work.mkdir(parents=True,exist_ok=True)
tree=work/"exact"
rust=Path(os.environ["RUST_TREE"]).resolve()
crate=tree/"modules/packages/clipboard"
laser=os.environ["LASER"]
env=dict(os.environ,TMPDIR=str(work))
mode=sys.argv[1:]
evidence=dict(compiler_pin=env["K_PIN"],rust_pin=env["EXACT3_PIN"],host=platform.platform(),
              compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest())
def stage(n):
    global data
    data=evidence[n]=dict(commands=[])
def run(*args,cwd=work,fail=False):
    command=shlex.join(map(str,args)).replace(laser,"$LASER").replace(str(work),"$WORK")
    data["commands"].append(command)
    r=subprocess.run(args,cwd=cwd,text=True,capture_output=True,env=env)
    if fail and r.returncode and '"failed"' in r.stdout and json.loads(r.stdout)["failed"]:
        return json.loads(r.stdout)["failed"]
    if r.returncode or fail:
        sys.exit(command+"\n"+r.stderr[-4000:]+r.stdout[-3000:])
    return r.stdout
def cargo(action,*args,pkg="exact-pkg-clipboard"):
    return run("cargo",action,"--offline","--locked","-p",pkg,*args,cwd=tree)
def literal(b):
    if isinstance(b,str): b=b.encode()
    return 'b"'+''.join('\\x%02x'%x for x in b)+'"'
from replay import replay
stage("rung1")
body="\n".join(Path(f+".lsrk").read_text() for f in Path("order").read_text().split())
body=re.sub('^from .*','',body,flags=re.M).expandtabs(2)
(work/"clipboard.lsrk").write_text(body)
data["source_sha256"]=hashlib.sha256(body.encode()).hexdigest()
data["rustc"]=run("rustc","--version").strip()
assert data["rustc"].startswith("rustc 1.100.1 ")
run(laser,"build","clipboard.lsrk","--lean","--release","--emit-abi",work,"--static-lib","libclipboard.a")
proof=json.loads(run(laser,"verify","clipboard.lsrk","--lean","--json"))
assert proof["ok"] and proof["lean_certify_ok"]
data.update(approved=proof["lean_approved_sites"],residual=proof["lean_total_sites"]-proof["lean_approved_sites"])
print("Lean",data["approved"],"approved",data["residual"],"residual",flush=True)
if mode==["build"]: sys.exit()
if tree.exists() and mode!=["capture"]: shutil.rmtree(tree)
if not tree.exists(): shutil.copytree(rust,tree,symlinks=True,ignore=lambda p,n: [".git","target"] if Path(p)==rust else [])
examples=crate/"examples"
examples.mkdir(exist_ok=True)
if mode==["bench"]:
    shutil.copyfile("oracle/bench.rs",examples/"bench.rs")
    shutil.copyfile(work/"clipboard.rs",examples/"clipboard.rs")
    cargo("rustc","--release","--example","bench","--","-Lnative="+str(work),"-lstatic=clipboard")
    def sample(arm):
        mac=sys.platform=="darwin"
        r=subprocess.run(["/usr/bin/time",*(["-l"] if mac else ["-f","%M"]),target/"release/examples/bench",arm],
                         capture_output=True,text=True,check=True,env=env)
        ns,total=map(int,r.stdout.split())
        rss=int(re.search(r"(\d+)\s+maximum resident set size",r.stderr)[1])//1024 if mac else int(r.stderr)
        return [ns,rss,total]
    for arm in ("rust","k"): sample(arm)
    pairs=[{a:sample(a) for a in (["rust","k"] if i%2==0 else ["k","rust"])} for i in range(7)]
    assert len({v[2] for p in pairs for v in p.values()})==1
    raw=dict(workload="CRC-32 IEEE, 8192 x 4096 bytes",units=["ns","peak RSS KiB","checksum"],pairs=pairs)
    print(json.dumps(raw))
    Path("oracle/baseline.json").write_text(json.dumps(raw,indent=2)+"\n")
    sys.exit()
stage("rung2")
shutil.copyfile("oracle/vectors.rs",examples/"vectors.rs")
raw=cargo("run","-q","--example","vectors")
rows=[json.loads(s) for s in raw.splitlines()]
vectors=Path("oracle/vectors.jsonl")
if mode==["capture"]: vectors.write_text(raw)
assert vectors.read_text()==raw
tests=list(replay(rows))
private=Path("oracle/private.lsrk").read_text().expandtabs(2)
tests.extend(re.findall(r"pub fn test_.*?(?=pub fn test_|\Z)",private,re.S))
data.update(vectors=len(rows),vectors_sha256=hashlib.sha256(raw.encode()).hexdigest())
suite="\n".join(tests)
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
    chosen="\n".join(t for t in tests if "test_clip_"+key+"_" in t)
    assert chosen
    (work/"mutant.lsrk").write_text(body.replace(old,new,1)+"\n"+chosen)
    data["refused"][old]=run(laser,"test","mutant.lsrk","--json",fail=True)
print(len(tests),"replays,",len(data["refused"]),"mutations refused",flush=True)
Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
