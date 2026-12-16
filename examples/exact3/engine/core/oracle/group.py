"""One private scratch build per group, with no writes to the reference tree."""
import re, csv, fcntl, hashlib, json, os, platform, shlex, shutil, subprocess, sys, tempfile
from pathlib import Path
from focused import focus
from join import diagnosis, join, sources, src

name=sys.argv[1]
folder=src/name
oracle=folder/"oracle"
sys.path.insert(0,str(oracle))
import harvest
laser=os.environ["LASER"]
rust=Path(os.environ["RUST_TREE"]).resolve()
tmp=Path(os.environ["TMPDIR"])
out=Path(tempfile.mkdtemp(prefix=name+".",dir=tmp))
print(out)
os.chdir(out)
mode=sys.argv[2] if len(sys.argv)>2 else "all"
assert mode in ("all","vectors","mutate","test")
def digest(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()

evidence={
    "group":name,"compiler_pin":os.environ.get("K_PIN") or os.environ["LASER_PIN"],
    "exact3_pin":os.environ["EXACT3_PIN"],"host":platform.platform(),
    "rust":subprocess.check_output(["rustc","--version"],text=True).strip(),
    "coverage_sha256":digest(folder/"coverage.csv"),"rungs":{"1":[],"2":[],"3":[]}
}

def run(*args,cwd=out,rung=2):
    cmd=shlex.join(list(map(str,args))).replace(str(src),"$CORE").replace(str(rust),"$RUST_TREE").replace(str(out),"$OUT").replace(laser,"$LASER").replace(os.environ["CARGO_TARGET_DIR"],"$CARGO_TARGET_DIR")
    print(cmd)
    p=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,text=True)
    evidence["rungs"][str(rung)].append(dict(command=cmd,exit=p.returncode))
    if p.returncode:
        print(diagnosis(args[2],p.stdout) if args[0]==laser and args[1]=="verify" else p.stdout[-2500:])
        p.check_returncode()
    return p.stdout

def verify(path,target):
    v=json.loads(run(laser,"verify",path,"--target="+target,"--lean","--json",rung=1))
    assert v["ok"] and v["lean_certify_ok"]
    approved=v["lean_approved_sites"]
    return dict(approved=approved,residual=v["lean_total_sites"]-approved)

# Resolve artifacts through Cargo regardless of its target layout.
messages=run("cargo","build","--offline","--locked","--release","-p","exact-core","--message-format=json",cwd=rust)
for line in messages.splitlines():
    m=json.loads(line)
    if m["reason"]=="compiler-artifact" and m["target"]["name"]=="exact_core":
        lib=next(f for f in m["filenames"] if f.endswith(".rlib"))
    if m["reason"]=="build-script-executed" and "exact-core@" in m["package_id"]:
        generated=Path(m["out_dir"])
harvest.prepare(rust,folder,generated,run)
for p in oracle.glob("*.rs"):
    shutil.copyfile(p,p.name)
run("rustc","--edition","2021","-O","-Cpanic=abort","--extern","exact_core="+lib,"main.rs")
run("./main")
evidence["vectors"]={}
tests="".join(p.read_text() for p in sorted(oracle.glob("*tests.lsrk")))
for p in sorted(out.glob("*.bin")):
    key=p.stem
    evidence["vectors"][key]=dict(bytes=p.stat().st_size,sha256=digest(p))
    data="".join("\\x%02x"%i for i in p.read_bytes())
    label="CORE_"+name.upper()+"_VEC_"+key.upper()
    tests+=f'\nconst {label}: Slice[u8]=b"{data}"\n@export_abi\npub fn test_core_{name}_{key}() -> bool:\n\tfacets no_gc, fuel\n\treturn core_{name}_{key}({label})\n'
Path("tests.lsrk").write_text(tests)
files=["types"]+getattr(harvest,"dependencies",[])+sources(name)
Path("unit.lsrk").write_text(join(files))
source=Path("unit.lsrk").read_text()
evidence["source"]=dict(files=files,sha256=digest("unit.lsrk"))
if mode=="vectors": sys.exit()
Path("replay.lsrk").write_text(source+tests)
passed=json.loads(run(laser,"test","replay.lsrk","--target=native64","--json"))
assert passed["ok"] and passed["arms"]==["native-o3","native-asan-ubsan","pilot"]
evidence["tests"]={k:passed[k] for k in ("arms","passed","failed")}
print(evidence["tests"])
native_cases=getattr(harvest,"native_cases",[])
native_only=["test_core_"+name+"_"+k for k in native_cases]
all_tests=re.findall(r"^(?:pub )?fn (test_core_\w+)\(",tests,re.M)
assert set(native_only)<=set(all_tests) and len(all_tests)==passed["passed"]
portable=[k for k in all_tests if k not in native_only]
evidence["native_only"]=native_cases
# The freestanding target has no Arena runtime. Project portable
# tests from the same functions, constants, and original call graph.
wasm=focus(source+tests,portable) if native_only else source+tests
Path("portable.lsrk").write_text(wasm)
evidence["lean"]={"native64":verify("replay.lsrk","native64"),"wasm32":verify("portable.lsrk","wasm32")}
run(laser,"build","portable.lsrk","--release","--lean","--target=wasm32","-o","replay.wasm",rung=1)
evidence["wasm_tests"]=int(run("node",src/"oracle/group.mjs"))
assert evidence["wasm_tests"]==len(portable)
print(evidence["lean"])
if mode=="mutate":
    failed=False
    for stem in sys.argv[3:] or sources(name):
        cmd=f'python3 oracle/group_audit.py {name} {out}/tests.lsrk {stem}'
        try:
            # The group's K replay is its cheapest refusing stage: no Rust build.
            print(run("kmutate",stem+".lsrk","--root",".","--fast",cmd,"--run",cmd,"--max","40","--jobs","2","--timeout","120","--out",out/(Path(stem).name+".tsv"),cwd=src))
        except subprocess.CalledProcessError:
            failed=True
    sys.exit(int(failed))
evidence["mutations"]=[]
# A refused seed is recorded under the hash of the compiler binary and the
# whole faulted unit, which embeds the K file, its tests, the vectors and
# the shared and vendored K. An unchanged fault is not rebuilt (WORKAROUNDS,
# "Mutation sweeps cost half of the fleet's CPU", item 3). A survivor is
# never recorded, so it runs every time.
seed_cache=Path(os.environ["LASER_CACHE_DIR"])/"refused-seeds"
seed_cache.mkdir(parents=True,exist_ok=True)
compiler=digest(laser)
evidence["mutations_cached"]=0
with (oracle/"seeds.tsv").open() as f:
    baselines={}
    survivors=[]
    for key,before,after in csv.reader(f,delimiter="\t"):
        if key not in baselines:
            focused=focus(source+tests,["test_core_"+name+"_"+key])
            Path("focused.lsrk").write_text(focused)
            result=json.loads(run(laser,"test","focused.lsrk","--target=native64","--json"))
            assert result["ok"] and result["passed"]==1
            baselines[key]=focused
        else:
            focused=baselines[key]
        assert focused.count(before)==1,before
        fault=focused.replace(before,after)
        recorded=seed_cache/(hashlib.sha256((compiler+"\0"+fault).encode()).hexdigest()+".json")
        if recorded.is_file():
            evidence["mutations"].append([key,before,after])
            evidence["mutations_cached"]+=1
            continue
        Path("fault.lsrk").write_text(fault)
        result=subprocess.run([laser,"test","fault.lsrk","--target=native64"],text=True,capture_output=True)
        transcript=result.stdout+result.stderr
        if not result.returncode or f"FAIL test_core_{name}_{key}:" not in transcript or "FuelExhausted" in transcript:
            print("mutation did not give a test rejection",key,repr(before),transcript[-1000:])
            survivors.append((key,before,after))
            continue
        evidence["mutations"].append([key,before,after])
        recorded.write_text(json.dumps(dict(group=name,key=key,before=before,after=after,compiler=compiler))+"\n")
print("rejected",len(evidence["mutations"]),"of which recorded earlier",evidence["mutations_cached"])
assert not survivors,survivors
evidence["rungs"]["2"].append(dict(command="$LASER test fault.lsrk --target=native64",rejected=len(evidence["mutations"])))
if mode=="test": sys.exit()
evidence["lean"]["production"]=verify("unit.lsrk","native64")
run(laser,"build","unit.lsrk","--release","--lean","--target=native64","--emit-abi","native",rung=1)
if hasattr(harvest,"generated"):
    evidence["generated"]=harvest.generated(lib,run)
# Retain the completed comparisons while waiting for the shared Cargo
# target. The integration gate is separate and always runs on full checks.
def record_progress():
    Path("progress.json").write_text(json.dumps(evidence,indent=2)+"\n")

evidence["integration_status"]="pending"
record_progress()
with (tmp/"adapter.lock").open("a") as lock:
    fcntl.flock(lock,fcntl.LOCK_EX)
    evidence["integration_status"]="running"
    try:
        run("bash",src/"oracle/group_adapter.sh",name,rung=3)
    except subprocess.CalledProcessError:
        evidence["integration_status"]="adapter failed"
        record_progress()
        raise
    results=evidence["integration"]={}
    for package in ["exact-core","exact-sdui-host","exact-core-plan",*getattr(harvest,"dependents",[])]:
        log=Path(package+".log").read_text()
        extra={}
        if package=="exact-core-release":
            # Its ceilings fail on the unmodified tree too: the adapter must
            # fail alike, printing the same sizes (oracle/release_sizes.sh).
            rows=re.findall(r"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;",log)
            adapter,unmodified=Path(package+".sizes").read_text().splitlines()
            assert adapter.split(" ",1)[1]==unmodified.split(" ",1)[1]
            extra=dict(sizes=adapter.split(" ",1)[1],unmodified_sizes=unmodified.split(" ",1)[1])
        else:
            rows=re.findall(r"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;",log)
        passed,failed,ignored=map(sum,zip(*(map(int,row) for row in rows)))
        assert package=="exact-core-release" or (passed and not failed)
        counts=Path(package+".counts").read_text()
        hits={k:int(n) for k,n in re.findall(r"^  (?:unit\.c:)?(laser_core_\w+):\n    Hash: .*\n    Counters: .*\n    Function count: (\d+)",counts,re.M) if int(n)}
        print(package,passed,hits)
        results[package]=dict(command=Path(package+".cmd").read_text().strip(),passed=passed,failed=failed,ignored=ignored,calls=hits,**extra)
    if hasattr(harvest,"example"):
        evidence["example"]=harvest.example()
    evidence["integration_status"]="checking calls"
    record_progress()
    for symbol in harvest.required:
        assert results["exact-core"]["calls"].get("laser_"+symbol,0)>0,symbol
    for package,symbol in getattr(harvest,"required_calls",[]):
        assert results[package]["calls"].get("laser_"+symbol,0)>0,symbol
    # A group whose code the plan crate never reaches says so (plan_calls),
    # with the dependent that does reach it in required_calls.
    if getattr(harvest,"plan_calls",True):
        assert results["exact-core-plan"]["calls"]
    else:
        assert any(package!="exact-core" for package,_ in harvest.required_calls)
evidence["integration_status"]="passed"
(folder/"evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
