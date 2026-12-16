import os,re,json,shutil,csv
from pathlib import Path
import group as g
import fault_run as fault

root=Path.cwd()
work=g.S/"extended"
local=work/"commands"
def join(files):
    return "\n".join(Path(f).read_text() for f in files)

def build(source):
    (work/"unit.lsrk").write_text(source)
    log=g.run([g.laser,"build",work/"unit.lsrk","--release","--lean","--emit-abi",work/"abi","--static-lib",work/"libunit.a"],"extended-lean")
    yes,total=map(int,re.search(r"LEAN (\d+)/(\d+)",log).groups())
    code=(work/"abi/unit.rs").read_text()
    entries=[]
    def inject(m):
        if m[1].startswith("gv_commands_") or m[1] in ("gv_record_step","gv_preflight_begin","gv_classify"):
            entries.append(m[1])
        return m[0]+'\n    if std::env::var("GV_BYPASS").as_deref()==Ok("'+m[1]+'"){return Ok(Default::default())}\n'
    binding=re.sub(r"(?m)^pub fn (gv_\w+)\([^\n]+\{",inject,code)
    assert entries[:3]==["gv_commands_classify","gv_commands_zero","gv_commands_viewport"]
    (work/"bridge.rs").write_text(binding)
    g.run(["rustc","--edition=2024","--crate-type=rlib","--crate-name","bridge",work/"bridge.rs","-L",f"native={work}","-lstatic=unit","-o",work/"libbridge.rlib"],"extended-bridge")
    return dict(approved=yes,total=total,residual=total-yes,sha256=fault.digest(source.encode())),entries

def prepare(data,mode):
    orig=g.S
    folder=local/"oracle"
    folder.mkdir(parents=True,exist_ok=True)
    (work/"oracle").mkdir(exist_ok=True)
    shutil.copyfile("../oracle/compare.in",work/"oracle/compare.in")
    shutil.copyfile("../shared.lsrk",work/"shared.lsrk")
    shutil.copyfile("oracle/adapter/compute_rows.in",folder/"compute_rows.rs")
    shutil.copyfile("oracle/adapter/encode.in",folder/"encode.rs")
    for p in Path("oracle").glob("*.in"):
        if p.stem!="commands":shutil.copyfile(p, folder/p.name)
    shutil.copyfile("oracle/expanded.py",folder/"stage.py")
    path=Path("oracle/extended-vectors")
    if mode!="record":shutil.copyfile(path,folder/"vectors")
    files=Path("join.txt").read_text().splitlines()[1:]
    prefix='from "shared.lsrk" import GvSlot, GvView\n'+Path("../core/slots.lsrk").read_text()+"\n"
    shutil.copyfile("../shared/flight.lsrk",work/"flight.lsrk")
    prefix='from "flight.lsrk" import GvFlightEntry, gv_flight_prefix\n'+prefix
    shutil.copyfile("../shared/view_lease.lsrk",work/"view_lease.lsrk")
    prefix='from "view_lease.lsrk" import GvViewLease, gv_view_lease_release\n'+prefix
    shutil.copyfile("../shared/encoder.lsrk",work/"encoder.lsrk")
    prefix='from "encoder.lsrk" import GvEncoderLease, gv_encoder_release\n'+prefix
    shutil.copyfile("../shared/presentation.lsrk",work/"presentation.lsrk")
    prefix='from "presentation.lsrk" import GvPictureEntry, gv_presentation_take\n'+prefix
    source=prefix+Path("../vendor/base/006/radix.lsrk").read_text()+"\n"+Path("commands.lsrk").read_text()+"\n"+join(files)
    providers=["../vendor/device/types.lsrk","../core/convert.lsrk"]
    providers+=["../admission/"+p for p in Path("../admission/join.txt").read_text().splitlines()[:5]]
    source+="\n"+next(line for line in Path("../vendor/manifest/bytes.lsrk").read_text().splitlines() if line.startswith("const GM_SPACE:"))+"\n"
    source+=Path("../vendor/manifest/hash.lsrk").read_text().split("// Opaque continuation",1)[0]
    source+="\n"+join(providers)
    # Match the lead's hoisting rules, keeping each module byte identical.
    modules={}
    body=[]
    for line in source.splitlines(keepends=True):
        m=re.fullmatch(r'from "(\w+\.lsrk)" import (.+)',line.strip())
        if not m:
            body.append(line)
            continue
        modules.setdefault(m[1],set()).update(s.strip() for s in m[2].split(","))
    for name in modules:
        if name!="shared.lsrk":shutil.copyfile(Path("../shared")/name,work/name)
    source="".join(f'from "{m}" import {", ".join(sorted(names))}\n' for m,names in sorted(modules.items()))+"".join(body)
    (folder/"guards.lsrk").write_text("\n\n// Refusal tests\n"+join(sorted(Path("oracle").glob("*_guards.lsrk"))))
    g.S=work
    data["extended_lean"],entries=build(source)
    g.S=orig
    return entries

def extra(data,mode):
    entries=prepare(data,mode)
    orig=g.S
    folder=local/"oracle"
    path=Path("oracle/extended-vectors")
    g.S=work
    try:
        os.chdir(local)
        data["extended"]=g.native(entries[3:])
        if mode=="record": shutil.copyfile(folder/"vectors",root/path)
        data["extended_replay"]=g.replay(entries[3:])
    finally:
        os.chdir(root)
        g.S=orig
    src=fault.test_exports((work/"replay.lsrk").read_bytes())
    (work/"portable.lsrk").write_bytes(src)
    g.run([g.laser,"build",work/"portable.lsrk","--target=wasm32","--release","--lean","-o",work/"portable.wasm"],"extended-wasm")
    wasm=int(g.run(["node","../oracle/wasm.cjs",work/"portable.wasm"],"extended-node"))
    assert wasm==data["extended_replay"]["tests"]
    data["extended_replay"]["wasm"]=wasm
    print(data["extended_replay"])

def sweep(file):
    # A campaign only borrows this unit's vectors and the symbols it calls.
    name=Path(file).stem
    key="commands/"+name
    source=Path(file).read_text()
    prefix=""
    files={file:source.encode(),"wasm.cjs":Path("../oracle/wasm.cjs").read_bytes()}
    if name in ("render","compute","scopes"):
        files["shared.lsrk"]=Path("../shared.lsrk").read_bytes()
        prefix='from "shared.lsrk" import GvSlot\n'+Path("../core/slots.lsrk").read_text()
    if name in ("copies","dispatch"):prefix=Path("native.lsrk").read_text()
    if name=="image":prefix=join(["../vendor/device/types.lsrk","commands.lsrk"])
    if name=="lease":
        files["encoder.lsrk"]=Path("../shared/encoder.lsrk").read_bytes()
        prefix='from "encoder.lsrk" import GvEncoderLease, gv_encoder_release\n'
    if name=="borrowed":prefix=Path("../vendor/base/006/radix.lsrk").read_text()
    if name in ("record","views"):
        files["view_lease.lsrk"]=Path("../shared/view_lease.lsrk").read_bytes()
        prefix='from "view_lease.lsrk" import GvViewLease, gv_view_lease_release\n'
    if name=="views":
        files["flight.lsrk"]=Path("../shared/flight.lsrk").read_bytes()
        prefix+='from "flight.lsrk" import GvFlightEntry, gv_flight_prefix\n'
    if name=="classify":prefix=Path("commands.lsrk").read_text()
    if name=="scopes":
        prefix=prefix.replace("import GvSlot\n","import GvSlot, GvView\n")+Path("render.lsrk").read_text()
    if name=="compute":
        prefix+=Path("render.lsrk").read_text().split("\n",1)[1].split("@export_abi")[0]
    if name in ("render","scopes"):
        # Keep all imports ahead of the mutation target and put its
        # body dependencies after it. Only the named file is mutated.
        files["pass_bindings.lsrk"]=Path("../shared/pass_bindings.lsrk").read_bytes()
        imports,helpers=[],[]
        for line in prefix.splitlines(keepends=True):
            (imports if line.startswith("from ") else helpers).append(line)
        prefix="".join(imports)
    for sibling in re.findall(r'(?m)^from "(\w+\.lsrk)" import',source):
        files[sibling]=(Path("../shared.lsrk") if sibling=="shared.lsrk" else Path("../shared")/sibling).read_bytes()
    if "native_result.lsrk" in files:files["shared.lsrk"]=Path("../shared.lsrk").read_bytes()
    entries=re.findall(r"@export_abi\npub fn (gv_\w+)",source)
    fragments=re.split(r"(?m)(?=^(?:pub )?fn )",(work/"tests").read_text().split("\n\n\n// Refusal tests")[0])
    tests="".join(p for p in fragments if p.startswith("fn gv_word") or any(e+"_" in p.split("(")[0] for e in entries))
    guards=Path("oracle/"+name+"_guards.lsrk")
    if guards.exists():tests+=guards.read_text()
    if name in ("render","scopes"):tests="".join(helpers)+"\n"+tests
    if name=="lease":tests=join(["pool.lsrk","encoder.lsrk"])+"\n"+tests
    if name=="frame":tests=Path("../vendor/device/types.lsrk").read_text()+"\n"+tests
    files["tests"]=fault.test_exports(tests.encode())
    files["prefix"]=(prefix+"\n").encode()
    assert all(("test_"+e+"_") in tests for e in entries)
    cmds=fault.commands(f"cat prefix {file} tests > mutated.lsrk && ")
    path=Path(f"oracle/{name}-sweep.json")
    if path.exists():
        saved=json.loads(path.read_text())
        if fault.matches(key,saved,files,cmds):
            fault.reuse(key,saved)
            return saved
    report,bad=fault.campaign(key,file,files,cmds)
    report["equivalent"]=[(r["line"],r["was"],r["became"],r["source"]) for r in bad]
    print(key,report["refused"],report["equivalent"],flush=True)
    with open("mutation-survivors.tsv") as handle:
        allowed={(r["line"],r["was"],r["became"]) for r in csv.DictReader(handle,delimiter="\t") if r["file"]==file and r["reason"].strip()}
    if {(r["line"],r["was"],r["became"]) for r in bad}==allowed:
        path.write_text(json.dumps(report,indent=2)+"\n")
    else:
        raise AssertionError((file,bad))
    return report
