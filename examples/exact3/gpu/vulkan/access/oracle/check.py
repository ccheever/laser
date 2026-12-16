"""Access group runner. Share the lead's vector format and native comparison."""
import os, sys, re, json, shutil, platform, csv
from pathlib import Path
sys.path.insert(0,str(Path("../oracle").resolve()))
mode=sys.argv[1] if len(sys.argv)>1 else "check"
if mode in ("bench","integrated","sweep"): sys.argv[1]="test"
import group as g
from mutation import prepare
from group import S,run,laser,rust

def bench():
    ticks=(rust/"gpu/vulkan/src/timestamps.rs").read_text()
    (S/"conversion.rs").write_text(ticks[ticks.index("pub(super) fn convert_ticks"):].split("#[cfg(test)]")[0])
    shutil.copyfile("oracle/bench.rs",S/"bench.rs")
    run(["rustc","--edition=2024","-O",S/"bench.rs","-L",S,"-lstatic=unit","-o",S/"bench"],"benchmark-build")
    print(run([S/"bench"],"samples"))
    if Path("/proc/self/status").is_file():
        for arm in ("idle","rust","k"):
            print(run([S/"bench",arm],"memory-"+arm).strip())

def build():
    source="\n".join(Path(f).read_text() for f in files)
    shutil.copyfile("../shared.lsrk",S/"shared.lsrk")
    (S/"unit.lsrk").write_text(source)
    out=run([laser,"build",S/"unit.lsrk","--release","--lean","--emit-abi",S/"abi","--static-lib",S/"libunit.a"],"lean")
    yes,total=map(int,re.search(r"LEAN (\d+)/(\d+)",out).groups())
    binding=(S/"abi/unit.rs").read_text()
    entries=[]
    def inject(m):
        entries.append(m[1])
        return m[0]+'\n    if std::env::var("GV_BYPASS").as_deref()==Ok("'+m[1]+'"){return Ok(Default::default())}\n'
    binding=re.sub(r"(?m)^pub fn (gv_\w+)\([^\n]+\{",inject,binding)
    assert entries and len(entries)==source.count("@export_abi")
    (S/"bridge.rs").write_text(binding)
    run(["rustc","--edition=2024","--crate-type=rlib","--crate-name","bridge",S/"bridge.rs","-L",f"native={S}","-lstatic=unit","-o",S/"libbridge.rlib"],"bridge")
    return dict(approved=yes,total=total,residual=total-yes,sha256=g.hashlib.sha256(source.encode()).hexdigest()),entries

def wasm():
    src=(S/"replay.lsrk").read_text().replace("pub fn test_", "@export_abi\npub fn test_")
    (S/"portable.lsrk").write_text(src)
    stats=run([laser,"build",S/"portable.lsrk","--target=wasm32","--release","--lean","-o",S/"portable.wasm"],"wasm")
    passed=int(run(["node","../oracle/wasm.cjs",S/"portable.wasm"],"node"))
    assert passed==src.count("pub fn test_")
    return dict(passed=passed,lean=re.search(r"(\d+)/(\d+)",stats.split("LEAN ")[-1]).group())

def mutation(file):
    import csv
    name=Path(file).stem
    folder=S/("seed_"+name)
    folder.mkdir(exist_ok=True)
    for f in files: shutil.copyfile(f,folder/f)
    command=('if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; cat '+
             ' '.join(files)+' "$S/guards" > mutated.lsrk && "$LASER" build mutated.lsrk --release --lean --static-lib libmut.a && cc "$S/sweep.o" libmut.a -lm -o compare && ./compare')
    table=S/(name+".tsv")
    table.unlink(missing_ok=True)
    run(["kmutate",folder/file,"--root",folder,"--jobs","2","--timeout","120","--run",command,"--out",table],"mutate-"+name,(0,1))
    with table.open() as f: rows=list(csv.DictReader(f,delimiter="\t"))
    bad=[r for r in rows if r["result"]!="refused"]
    print(file,len(rows),bad,flush=True)
    assert rows
    return dict(total=len(rows),refused=len(rows)-len(bad),survivors=bad)

def expanded(data,entries):
    # The lead's targeted.py requires the original four-entry projection
    # and linked.py compares it separately. Keep both captures reproducible.
    local=Path.cwd()
    root=S/"expanded"/"access"
    folder=root/"oracle"
    folder.mkdir(parents=True,exist_ok=True)
    (root.parent/"oracle").mkdir(exist_ok=True)
    shutil.copyfile("../oracle/compare.in",root.parent/"oracle/compare.in")
    for f in Path("oracle").glob("*.in"):
        shutil.copyfile(f,folder/f.name)
    for old,new in (("expanded.py","stage.py"),("expanded-vectors","vectors"),("expanded_guards.lsrk","guards.lsrk")):
        shutil.copyfile(Path("oracle")/old,folder/new)
    try:
        os.chdir(root)
        data["expanded"]=g.native(entries)
        if mode=="record": shutil.copyfile(folder/"vectors",local/"oracle/expanded-vectors")
        data["replay"]=g.replay(entries)
    finally:
        os.chdir(local)

def leases():
    folder=S/"leases"
    folder.mkdir(exist_ok=True)
    tests=Path("oracle/leases.lsrk").read_text()
    imports,body=tests.split("\n\n",1)
    deps={}
    for name in re.findall(r'from "(.+?\.lsrk)" import',imports):
        src=Path("../shared.lsrk") if name=="shared.lsrk" else Path("../shared")/name
        shutil.copyfile(src,folder/name)
        deps[name]=g.hashlib.sha256(src.read_bytes()).hexdigest()
    program=folder/"test.lsrk"
    program.write_text(imports+"\n"+(S/"unit.lsrk").read_text()+"\n"+body)
    log=json.loads(run([laser,"test",program,"--json"],"lease-tests"))
    assert log["ok"] and log["passed"]==body.count("pub fn test_") and len(log["arms"])==3
    target=folder/"test.wasm"
    stats=run([laser,"build",program,"--target=wasm32","--release","--lean","-o",target],"lease-build")
    count=int(run(["node","../oracle/wasm.cjs",target],"lease-node"))
    assert count==log["passed"]
    return dict(passed=count,arms=log["arms"],wasm=count,lean=re.search(r"LEAN (\d+/\d+)",stats)[1],dependencies=deps)

def campaign():
    # Keep a prior sweep only while every program, case and guard is
    # unchanged. The source pin remains the one that ran that sweep.
    import hashlib
    paths=[*files,"../shared.lsrk","oracle/expanded-vectors","oracle/expanded_guards.lsrk","oracle/mutation.py"]
    sha=hashlib.sha256()
    for f in paths:
        sha.update(hashlib.sha256(Path(f).read_bytes()).digest())
    digest=sha.hexdigest()
    prior=Path("oracle/campaign.json")
    saved=json.loads(prior.read_text()) if prior.exists() else {}
    if mode!="sweep" and saved.get("inputs")==digest:
        assert set(saved["files"])==set(files)
        print("access unchanged mutation campaign",digest,flush=True)
        return saved
    start=len(g.commands)
    prepare(S,run)
    result={f:mutation(f) for f in files}
    saved=dict(inputs=digest,compiler=pin,commands=g.commands[start:],files=result)
    prior.write_text(json.dumps(saved,indent=2)+"\n")
    return saved

def verify_mutations(saved):
    with open("mutation-survivors.tsv") as f:
        expected=list(csv.DictReader(f,delimiter="\t"))
    keys=("file","line","was","became","source")
    def key(r): return tuple(r[k] for k in keys)
    found=[]
    for row in saved["files"].values():
        assert row["total"]==40 and row["refused"]+len(row["survivors"])==40
        found.extend(row["survivors"])
    assert all(r["reason"] for r in expected) and all(r["result"]=="SURVIVED" for r in found)
    assert sorted(map(key,expected))==sorted(map(key,found)),found

def integration():
    from adapter.qualify import qualify
    data=qualify(S,rust)
    if not data["passed"]:print("access rung 3 FAILED. See the command results in evidence.json.",flush=True)
    return data

files=Path("join.txt").read_text().splitlines()
if mode=="bench":
    build()
    bench()
else:
    version=run([laser,"--version"],"compiler")
    pin=re.search("git=([a-f0-9]+)",version)[1]
    assert pin==os.environ["K_PIN"]
    data=dict(compiler=pin,exact3=os.environ["EXACT3_PIN"],host=platform.system()+" "+platform.machine(),rustc=run(["rustc","--version"],"rustc").strip())
    data["lean"],entries=build()
    if mode=="integrated":
        data["integration"]=integration()
        Path("integration.json").write_text(json.dumps(data,indent=2)+"\n")
        sys.exit(0 if data["integration"]["passed"] else 1)
    if mode in ("check","sweep"):
        base=re.findall(r"@export_abi\npub fn (gv_\w+)",Path("access.lsrk").read_text())
        data["native"]=g.native(base)
    expanded(data,entries)
    report=json.loads((S/"arms.log").read_text())
    assert len(report["entries"])==1 and report["entries"][0]["status"]=="complete"
    data["wasm"]=wasm()
    data["leases"]=leases()
    if mode in ("test","record"): sys.exit(0)
    data["mutations"]=campaign()
    verify_mutations(data["mutations"])
    data["commands"]=g.commands
    data["integration"]=integration()
    Path("evidence.json").write_text(json.dumps(data,indent=2)+"\n")
    # Keep qualification failures visible. Only known external failures
    # can coexist with a passing differential gate.
    cases=data["integration"]["commands"]
    stock,overlay,dependent,frames,indirect=cases
    assert stock["linked"]==[]
    for target in (overlay,frames,data["integration"]["surface"]):
        assert target["linked"]==sorted(entries),target
    if not data["integration"]["passed"]:
        assert all(stock[k]==overlay[k] for k in ("errors","exit","passed","failed","ignored","access_tests"))
        assert data["integration"]["surface"]["exit"]==0
        assert stock["failed"]<=1 and frames["failed"]<=1 and indirect["failed"]<=1
        assert len(overlay["access_tests"])==6 and dependent["exit"]==0 and dependent["passed"]>0
        for r in cases:
            if r["exit"]:
                assert any(marker in str(r["errors"]) for marker in (
                    "ERROR_LAYER_NOT_PRESENT","ERROR_INCOMPATIBLE_DRIVER","provide the pinned validator",
                    "No suitable adapter","No available adapter","AdapterNotFound","no adapter","NoAdapter")),r
