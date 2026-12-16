"""Access group runner. Share the lead's vector format and native comparison."""
import os, sys, re, json, shutil, platform, csv
from pathlib import Path
sys.path.insert(0,str(Path("../oracle").resolve()))
mode=sys.argv[1] if len(sys.argv)>1 else "check"
if mode in ("bench","integrated","sweep"): sys.argv[1]="test"
import group as g
import owners
from support import support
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
    source=owners.join(S,source)
    (S/"unit.lsrk").write_text(source)
    out=run([laser,"build",S/"unit.lsrk","--release","--lean","--emit-abi",S/"abi","--static-lib",S/"libunit.a"],"lean")
    yes,total=map(int,re.search(r"LEAN (\d+)/(\d+)",out).groups())
    binding=(S/"abi/unit.rs").read_text()
    entries=[]
    def inject(m):
        entries.append(m[1])
        return m[0]+'\n    if std::env::var("GV_BYPASS").as_deref()==Ok("'+m[1]+'"){return Ok(Default::default())}\n'
    binding=re.sub(r"(?m)^pub fn (gv_\w+)\([^\n]+\{",inject,binding)
    binding=re.sub(r'(?ms)^pub fn (gv_\w+)\(.*?^    Ok\(out_ret\)', lambda m:m[0][:-len("Ok(out_ret)")]+f'Ok(if std::env::var("GV_REPLACE").as_deref()==Ok("{m[1]}"){{out_ret^1}}else{{out_ret}})',binding)
    # For the provenance run, tag both outputs *after* a successful K call.
    # A fallback that computes the same value still loses the tag.
    binding=binding.replace("    Ok(if std::env::var(\"GV_REPLACE", '''    if std::env::var_os("GV_MARK").is_some() {
        q[0] ^= 1 << 63;
        out_ret ^= 1 << 31;
    }
    Ok(if std::env::var("GV_REPLACE''')
    assert binding.count("GV_MARK")==binding.count("GV_REPLACE")==len(entries)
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

def expanded(data,entries):
    # The lead's targeted.py requires the original four-entry projection
    # and linked.py compares it separately. Keep both captures reproducible.
    local=Path.cwd()
    root=S/"expanded"/"access"
    folder=root/"oracle"
    folder.mkdir(parents=True,exist_ok=True)
    (root.parent/"oracle").mkdir(exist_ok=True)
    common=Path("../oracle/compare.in").read_text()
    call="let code = bridge::$call(&mut actual).unwrap();"
    assert common.count(call)==1
    common=common.replace(call,call+'''
        let code = if std::env::var_os("GV_MARK").is_some() {
            let returned = if std::env::var("GV_RUST").as_deref()==Ok(stringify!($call)) {
                actual.clone_from(&expected);
                status
            } else {code};
            actual[0] ^= 1u64 << 63;
            returned ^ (1u32 << 31)
        } else {code};''')
    (root.parent/"oracle/compare.in").write_text(common)
    for f in Path("oracle").glob("*.in"):
        shutil.copyfile(f,folder/f.name)
    for old,new in (("expanded.py","stage.py"),("expanded-vectors","vectors"),("expanded_guards.lsrk","guards.lsrk")):
        shutil.copyfile(Path("oracle")/old,folder/new)
    (folder/"guards.lsrk").write_text(owners.guards())
    try:
        os.chdir(root)
        data["expanded"]=g.native(entries)
        # Exercise a second fault after K has edited the caller's loan.
        binary=next(a["executable"] for a in map(json.loads,(S/"cargo.log").read_text().splitlines()) if a.get("executable") and a["target"]["name"]=="gv_access")
        for entry in entries:
            log=run([binary,"--test-threads=1"],"replace-"+entry,(101,),{"GV_REPLACE":entry})
            assert "differential "+entry in log and " ... FAILED" in log
        data["expanded"]["replacements_refused"]=entries
        args=[binary,"--test-threads=1"]
        good=run(args,"marked",env={"GV_MARK":"1"})
        assert "test result: ok." in good
        refused=[]
        for entry in entries:
            log=run(args,"rust-"+entry,(101,),{"GV_MARK":"1","GV_RUST":entry})
            assert "differential "+entry in log and " ... FAILED" in log
            refused.append(entry)
        data["expanded"]["rust_refused"]=refused
        if mode=="record": shutil.copyfile(folder/"vectors",local/"oracle/expanded-vectors")
        data["replay"]=g.replay(entries)
    finally:
        os.chdir(local)

def leases():
    folder=S/"leases"
    folder.mkdir(exist_ok=True)
    tests=Path("oracle/leases.lsrk").read_text()
    witnesses=sorted(Path("repro").glob("*.lsrk"))
    for path in witnesses:
        tests+="\n"+path.read_text().replace("pub fn test_", "@export_abi\npub fn test_")
    imports,body=tests.split("\n\n",1)
    deps={}
    for name in re.findall(r'from "(.+?\.lsrk)" import',imports):
        src=Path("../shared.lsrk") if name=="shared.lsrk" else Path("../shared")/name
        shutil.copyfile(src,folder/name)
        deps[name]=g.hashlib.sha256(src.read_bytes()).hexdigest()
    program=folder/"test.lsrk"
    program.write_text(owners.join(folder,"\n".join(Path(f).read_text() for f in files),tests))
    log=json.loads(run([laser,"test",program,"--json"],"lease-tests"))
    assert log["ok"] and log["passed"]==body.count("pub fn test_") and len(log["arms"])==3
    target=folder/"test.wasm"
    stats=run([laser,"build",program,"--target=wasm32","--release","--lean","-o",target],"lease-build")
    count=int(run(["node","../oracle/wasm.cjs",target],"lease-node"))
    assert count==log["passed"]
    return dict(passed=count,arms=log["arms"],witnesses=[str(f) for f in witnesses],wasm=count,lean=re.search(r"LEAN (\d+/\d+)",stats)[1],dependencies=deps)

def campaign():
    # Keep the original sweep bound to the exact original vector bytes.
    # A changed source, test or case triggers just its own sweep.
    saved=json.loads(Path("oracle/campaign.json").read_text())
    root=(S/"unit.lsrk").read_text()
    result=owners.trials(S,run,g.commands,root,mode=="sweep")
    base=owners.original(files,S,run,g.commands,root,saved,mode=="sweep")
    return dict(inputs=saved["inputs"],compiler=saved["compiler"],commands=saved["commands"],
                files={**base,**result})

def verify_mutations(saved):
    with open("mutation-survivors.tsv") as f:
        expected=list(csv.DictReader(f,delimiter="\t"))
    keys=("file","line","was","became","source")
    def key(r): return tuple(r[k] for k in keys)
    found=[]
    for row in saved["files"].values():
        assert row["total"]>0 and row["refused"]+len(row["survivors"])==row["total"]
        found.extend(row["survivors"])
    assert all(r["reason"] for r in expected) and all(r["result"]=="SURVIVED" for r in found)
    assert sorted(map(key,expected))==sorted(map(key,found)),found

def integration():
    from adapter.qualify import qualify
    data=qualify(S,rust)
    if data.get("skipped"):print("access rung 3 skipped.",data["reason"],flush=True)
    elif not data["passed"]:print("access rung 3 FAILED. See the command results in evidence.json.",flush=True)
    return data

manifest=Path("join.txt").read_text().splitlines()
files=[f for f in manifest if not f.startswith("owner/")]
assert manifest==files+["owner/"+name for name in owners.names()]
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
    data["support"]=support(S,rust,run,16 if mode in ("test","record") else 1024)
    if mode in ("test","record"): sys.exit(0)
    data["mutations"]=campaign()
    verify_mutations(data["mutations"])
    data["commands"]=g.commands
    data["controls"]={"exports":len(entries),"skipped":len(data["expanded"]["bypasses_refused"]),
                      "replaced":len(data["expanded"]["replacements_refused"]),
                      "rust_answers":len(data["expanded"]["rust_refused"])}
    adapters=set(re.findall(r"laser::(gv_\w+)", "".join(f.read_text() for f in Path("oracle/adapter").glob("*.in"))
                           +Path("oracle/adapter/install.py").read_text()))
    assert adapters and adapters<=set(entries)
    data["controls"]["adapter_entries"]=sorted(adapters)
    data["sources"]={str(f):g.hashlib.sha256(f.read_bytes()).hexdigest() for f in
                     [*(Path(f) for f in files),*(Path("owner")/f for f in owners.names())]}
    data["integration"]=integration()
    Path("evidence.json").write_text(json.dumps(data,indent=2)+"\n")
    # Keep qualification failures visible. Only known external failures
    # can coexist with a passing differential gate.
    if data["integration"].get("skipped"):
        assert platform.system()=="Darwin" and not data["integration"]["passed"]
        sys.exit(0)  # Only the differential gate is available here.
    cases=data["integration"]["commands"]
    stock,overlay,dependent,frames,indirect=cases
    assert stock["linked"]==[]
    # Native linking also brings in the public functions of the sibling
    # modules. These are separate from our instrumented ABI entry points.
    shared=set()
    for module in re.findall(r'^from "(.+?\.lsrk)" import', (S/"unit.lsrk").read_text(), re.M):
        shared.update(re.findall(r"^pub fn (gv_\w+)", (S/module).read_text(), re.M))
    assert shared and shared.isdisjoint(entries)
    expected=sorted(shared.union(entries))
    for target in (overlay,frames,data["integration"]["surface"]):
        assert target["linked"]==expected,target
    if not data["integration"]["passed"]:
        assert all(stock[k]==overlay[k] for k in ("errors","exit","passed","failed","ignored","access_tests"))
        assert data["integration"]["surface"]["exit"]==0
        assert stock["failed"]<=1 and frames["failed"]<=1 and indirect["failed"]<=1
        assert len(overlay["access_tests"])==6 and dependent["exit"]==0 and dependent["passed"]>0
        for key in ("traces","seeded_traces"):
            traces=data["integration"][key]
            if traces["exit"]==0:
                assert traces["passed"]==1,traces
            else:
                assert traces["failed"]==1 and any(x in str(traces["errors"]) for x in
                    ("Vulkan loader lists no VK_KHR_surface","ERROR_LAYER_NOT_PRESENT","ERROR_INCOMPATIBLE_DRIVER")),traces
        for r in cases:
            if r["exit"]:
                assert any(marker in str(r["errors"]) for marker in (
                    "ERROR_LAYER_NOT_PRESENT","ERROR_INCOMPATIBLE_DRIVER","provide the pinned validator",
                    "No suitable adapter","No available adapter","AdapterNotFound","no adapter","NoAdapter")),r
