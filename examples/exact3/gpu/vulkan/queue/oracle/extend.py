"""Run each additional owner in isolation, preserving the lead's snapshot oracle."""
import json, os, re, shutil, sys, csv
from pathlib import Path

sys.path.insert(0, str(Path("../oracle").resolve()))
import group as g
import fault_run as faults
import laser_report
import controls

root=Path.cwd()
work=g.S
rust=g.rust/"gpu/vulkan"
evidence=Path("evidence.json")
old=json.loads(evidence.read_text())
archive=Path("oracle/sweeps.json")
archived=json.loads(archive.read_text()) if archive.exists() else {}
data={}
only=sys.argv[2] if len(sys.argv)>2 else None
trials=2048 if only else 1_000_000
siblings={}

def prepare_registry(crate):
    src=prepare_register(crate)
    host=(crate/"src/host.rs").read_text()
    method=host[host.index("    pub fn register_manifest"):host.index("    /// The bundle admission")]
    src=src[:src.index("mod bridge {")]+src[src.index("mod model {"):]
    src=src[:src.index("fn row(")]+src[src.index("const MAGIC"):]
    body=Path("oracle/registry.in").read_text().replace("// HOST_REGISTER",method)
    return src[:src.rindex("\n}")]+Path("oracle/octets.in").read_text()+body.replace("GENERATED",str(trials))+"\n}\n"

def prepare_catalog(crate):
    base=prepare_register(crate)
    pre=base[base.index("const MAGIC"):base.rindex("\n}")]
    reg=Path("oracle/register.in").read_text()
    body=Path("oracle/catalog.in").read_text().replace("GENERATED",str(trials))
    return Path("oracle/octets.in").read_text()+body+pre+reg[reg.index("fn artifact("):reg.index("fn row(")]

def prepare_targets(crate):
    host=(crate/"src/host.rs").read_text()
    present=(crate/"src/present.rs").read_text()
    live=present[present.index("    pub(super) fn surface_live"):present.index("    fn rebuild_surface")]
    targets=host[host.index("    pub fn offscreen_target"):host.index("    /// Safe registration")]
    close=host[host.index("    pub fn close_with_validation_messages"):host.index("    pub fn device_type")]
    body=Path("oracle/targets.in").read_text().replace("// METHODS",live+targets+close)
    return Path("oracle/octets.in").read_text()+body.replace("GENERATED",str(trials))

def prepare_journal(crate):
    gen=(crate/"src/generation.rs").read_text()
    reply=gen[gen.index("    pub(super) fn reply"):gen.index("    /// The one path")]
    loss=gen[gen.index("    fn record_loss"):gen.index("    /// Turns a failure")]
    publish=gen[gen.index("    pub(super) fn publish_faults"):gen.index("\n}\n\n/// Retries")]
    body=Path("oracle/journal.in").read_text().replace("// METHODS",reply+loss+publish)
    return Path("oracle/octets.in").read_text()+body.replace("GENERATED",str(trials))

def byte_tests(unit,rows):
    code=Path("oracle",unit+"_guards.lsrk").read_text()
    for i,(entry,q,text,answer) in enumerate(rows):
        n=len(answer)
        raw=literal(b"".join(word.to_bytes(8,"little") for word in q))
        code+=f"""
pub fn test_{entry}_{i}() -> bool:
    facets fuel
    let words={raw}
    let text={literal(text)}
    var q: FixedArray[u64, {len(q)}]=fixed_new()
    var dst: FixedArray[u8, {max(1,n)}]=fixed_new()
    for j in 0..<q.len:
        q[j]=words.read_u64_le(j*8)
"""
        if n:
            code+=f"    if {entry}(q: q.as_slice(), text:, edit dst: dst.as_mut_slice().take_mut({n-1}))!=GM_SPACE: return false\n"
        code+=f"""    if {entry}(q: q.as_slice(), text:, edit dst: dst.as_mut_slice())!={n}: return false
    return dst.as_slice().eq_at(0,{literal(answer)})
"""
    return code.replace("    ","\t")

def prepare_drain(crate):
    poll=prepare_poll(crate).split("    fn snapshot(")[0]+"}\n"
    poll=poll.replace("struct Log(u64);","struct Log(u64,Vec<u64>);").replace(
        "fn retire(&mut self,_:u64){self.0+=1}", "fn retire(&mut self,id:u64){self.1.push(id)}")
    return poll+Path("oracle/drain.in").read_text().replace("GENERATED",str(trials))+"\n}\n"

def traces(body):
    return Path("../oracle/compare.in").read_text()+"\nmod controller {\n"+Path("oracle/trace.in").read_text()+body+"\n}\n"

def warm():
    body=Path("../workers/cache.lsrk").read_text()
    at=body.index("pub fn gv_cache_warm")
    return body[at:body.index("\n\n",at)]+"\n"

def prepare_projection(crate):
    base=prepare_register(crate)
    pre=base[base.index("const MAGIC"):base.rindex("\n}")]
    reg=Path("oracle/register.in").read_text()
    return Path("oracle/projection.in").read_text().replace("GENERATED",str(trials))+pre+reg[reg.index("fn artifact("):reg.index("#[test]")]

def projection_tests(rows):
    tests="""
pub fn test_gv_queue_project_invalid() -> bool:
    var q: FixedArray[u64, 9]=fixed_new()
    return gv_queue_project(s: b"", edit q: q.as_mut_slice())==2
"""
    bytes0,words0=rows[0]
    missing=bytes0[:words0[9]-16]+[0]*8
    tests+=f"""
pub fn test_gv_queue_project_empty() -> bool:
    var q: FixedArray[u64, 9]=fixed_new()
    if gv_queue_project(s: {literal(missing)}, edit q: q.as_mut_slice())!=2: return false
    return gv_queue_project(s: {literal(bytes(96))}, edit q: q.as_mut_slice())==0
"""
    for i,(s,expected) in enumerate(rows):
        words=literal(b"".join(n.to_bytes(8,"little") for n in expected))
        tests+=f"""
pub fn test_gv_queue_project_{i}() -> bool:
    let s={literal(s)}
    let expected={words}
    var q: FixedArray[u64, {len(expected)}]=fixed_new()
    for i in 0..<q.len:
        q[i]=91
    q[0]={expected[0]}
    q[1]={expected[1]}
    if gv_queue_project(s:, edit q: q.as_mut_slice().take_mut(8))!=3: return false
    if gv_queue_project(s:, edit q: q.as_mut_slice().take_mut({len(expected)-1}))!=3: return false
    if gv_queue_project(s:, edit q: q.as_mut_slice())!=0: return false
    for i in 0..<q.len:
        if q[i]!=expected.read_u64_le(8*i): return false
    return true
"""
    return tests.replace("    ","\t")

def prepare_register(crate):
    lib=(crate/"src/lib.rs").read_text()
    limits=(crate/"src/preflight/limits.rs").read_text()
    tests=(crate.parent/"manifest/src/vulkan/tests.rs").read_text()
    mod=(crate.parent/"manifest/src/vulkan/mod.rs").read_text()
    toml=crate/"Cargo.toml"
    toml.write_text(toml.read_text().replace("[dev-dependencies]\n",'[dev-dependencies]\nexact-gpu-manifest = { path = "../manifest" }\n'))
    body=Path("oracle/register.in").read_text()
    body+=mod[mod.index("const MAGIC"):mod.index("/// SPIR-V capability")]
    body+=tests[tests.index("fn base()"):tests.index("fn sealed")]
    checks=limits[limits.index("pub(crate) fn check_shader_capabilities"):limits.index("/// Refuses compute pipelines")]
    register=lib[lib.index("    fn register("):lib.index("    pub fn profile(")]
    return traces(body.replace("// CHECK_CAPS",checks).replace("// REGISTER",register))

def prepare_session(crate):
    lib=(crate/"src/lib.rs").read_text()
    host=(crate/"src/host.rs").read_text()
    cache=(crate/"src/cache.rs").read_text()
    types=lib[lib.index("macro_rules! counters"):lib.index("struct Flight")]
    columns=types.split("counters!(")[1].split(");")[0].replace(",","").split()
    types+=cache[cache.index("#[derive(Clone, Debug, Default, PartialEq, Eq)]\npub struct PipelineCacheReport"):cache.index("/// The device and driver")]
    types+=lib[lib.index("fn identity("):lib.index("impl<M: Mode> Device")]
    methods=lib[lib.index("    fn from_context"):lib.index("    /// The device's pipeline cache")]
    methods+=lib[lib.index("    pub fn pipeline_cache"):lib.index("    /// Registers the call")]
    methods+=lib[lib.index("    pub fn adapter_identity"):lib.index("    pub fn take_validation")]
    methods+=lib[lib.index("    #[cfg(debug_assertions)]\n    pub fn counters"):lib.index("    fn replacement")]
    methods+=lib[lib.index("    fn capabilities("):lib.index("    fn submit(&mut")]
    methods+=host[host.index("    pub fn device_type"):host.index("    pub fn name(&self)",host.index("    pub fn device_type"))]
    methods+=host[host.index("    pub fn is_lost"):host.index("    /// Ends the current generation")]
    body=Path("oracle/session.in").read_text().replace("// TYPES",types).replace("// METHODS",methods)
    body=body.replace("// COUNTER_CALLS","\n".join(f"{i}=>d.counters.{c}(n)," for i,c in enumerate(columns,2)))
    body=body.replace("/* COUNTER_FIELDS */",",".join(f"c.{c}" for c in columns))
    return Path("../oracle/compare.in").read_text()+"mod session {\n"+body+"\n}\n"

def prepare_submit(crate):
    lib=(crate/"src/lib.rs").read_text()
    enc=(crate/"src/encode.rs").read_text()
    body=lib[lib.index("    fn submit_work("):lib.index("    /// Runs one frame")]
    work=enc[enc.index("#[derive(Debug, PartialEq, Eq)]\npub(super) enum Work"):enc.index("/// Returns a valid 16-byte")]
    work=work[:work.index("pub(super) fn classify")]+work[work.index("fn records_commands"):]
    return traces(Path("oracle/submit.in").read_text().replace("// SUBMIT_BODY",body).replace("// WORK_BODY",work))

def prepare_turn(crate):
    poll=prepare_poll(crate).split("    fn snapshot(")[0]+"}\n"
    poll=poll.replace("transfers:u32","transfers:Vec<u64>")
    poll=poll[:poll.index("impl Belt {")]+"""impl Belt {
        fn finish(&self,ids:Vec<u64>)->impl Iterator<Item=ReplyBody>+use<>{
            ids.into_iter().map(|id|ReplyBody::BufferReadback{id,bytes:vec![]})
        }
    }
"""+poll[poll.index("struct Times;"):]
    return poll+Path("oracle/turn.in").read_text().replace("GENERATED",str(trials))+"\n}\n"

def prepare_poll(crate):
    files=[(crate/"src"/(f+".rs")).read_text() for f in ("lib","generation","host")]
    lib,gen,host=files
    env=Path("oracle/queue.in").read_text()
    pre=env[:env.index("struct Flight")]+env[env.index("struct View"):env.index("#[derive(Default)]\nstruct Queue")]
    methods=lib[lib.index("    fn reap("):lib.index("    fn wait_oldest")]
    methods+=gen[gen.index("    pub(super) fn reply"):gen.index("    /// The one path")]
    methods+=gen[gen.index("    fn record_loss"):gen.index("    /// Turns a failure")]
    methods+=gen[gen.index("    pub(super) fn publish_faults"):gen.index("\n}\n\n/// Retries")]
    methods+=host[host.index("    pub fn offscreen_target"):host.index("    /// Safe registration")]
    methods+=host[host.index("    pub fn awaits_present_fault"):host.rindex("\n}")]
    return Path("../oracle/compare.in").read_text()+"mod journal {\n"+pre+Path("oracle/poll.in").read_text().replace("// METHODS",methods)+"\n}\n"

def prepare_renew(crate):
    src=prepare_generation(crate)
    src=src[:src.index("mod bridge {")]+src[src.index("const LOST:"):]
    src=src[:src.index("struct Queue {")]+src[src.index("#[derive(Default)]\nstruct Table"):]
    # The surface stand-in lends distinct old/new chain identities.
    src=src.replace("Ok(Self(self.0,false,0,None))","Ok(Self(self.0,false,self.2+1,None))")
    return src[:src.index("#[test]\nfn replacements()")]+Path("oracle/renew.in").read_text().replace("GENERATED",str(trials))+"\n}\n"

def prepare_generation(crate):
    original=(crate/"src/generation.rs").read_text()
    close=original[original.index("    pub(super) fn close_generation"):original.index("    pub(super) fn reply")]
    # Observe the by-value release argument at the boundary.
    close=close.replace("rule: present::Release) {","rule: present::Release) { self.observed=Some(rule);")
    recover=original[original.index("    pub fn recover_device"):original.index("    // Establish evidence")]
    retry=original[original.index("fn retry_transient"):original.index("impl<M: Mode> Drop")]
    with_enum=original[original.index("#[derive"):original.index("impl<M: Mode> GraphicsQueue")]
    return traces(with_enum+Path("oracle/generation.in").read_text().replace("// CLOSE_BODY",close)
                  .replace("// RECOVER_BODY",recover).replace("// RETRY_BODY",retry))

def prepare_bundle(crate):
    host=(crate/"src/host.rs").read_text()
    tests=(crate.parent/"manifest/src/vulkan/tests.rs").read_text()
    mod=(crate.parent/"manifest/src/vulkan/mod.rs").read_text()
    script=Path("oracle/bundle.in").read_text()
    script+=host[host.index("fn decode_manifest"):host.index("impl VulkanAdapter")]
    script+=mod[mod.index("const MAGIC"):mod.index("/// SPIR-V capability")]
    script+=tests[tests.index("fn base()"):tests.index("fn sealed")]
    toml=crate/"Cargo.toml"
    toml.write_text(toml.read_text().replace("[dev-dependencies]\n",'[dev-dependencies]\nexact-gpu-manifest = { path = "../manifest" }\n'))
    return "mod controller {\n"+script.replace("1_000_000",str(trials))+"\n}\n"

def bundle_prefix():
    path=Path("../vendor/manifest")
    seals=(rust/"baked-shaders.txt").read_text().splitlines()
    assert re.findall('GV_QUEUE_SEALS: Slice\\[u8\\]=b"([a-f0-9]+)"',Path("bundle/host.lsrk").read_text())==["".join(seals)]
    latest=max(x for x in Path("../../../base/snapshot").iterdir() if x.is_dir() and x.name.isdigit())
    copy=next(Path("vendor/base").glob("*/text.lsrk"))
    assert copy.read_bytes()==(latest/"text.lsrk").read_bytes(),latest
    print("base/text matches snapshot",latest.name,flush=True)
    return "\n".join((copy if name.startswith("vendor/base/") else path/(name+".lsrk")).read_text()
        for name in (path/"order").read_text().splitlines())+"\n"

def literal(bs):
    return 'b"'+''.join('\\x%02x'%x for x in bs)+'"'

def bundle_tests(rows):
    tests=Path("oracle/bundle_guards.lsrk").read_text()
    for i,(mode,pin,s,n,expected) in enumerate(rows):
        call=f'gv_queue_name(s: {literal(s)}, ' if mode==2 else f'gv_queue_manifest(pinned: {mode}, pin: {literal(pin)}, s: {literal(s)}, '
        tests+=f'''\npub fn test_gv_queue_bundle_{i}() -> bool:
\tvar dst: FixedArray[u8, 2048]=fixed_new()
\tif {call}edit dst: dst.as_mut_slice())!={n}: return false
\treturn dst.as_slice().eq_at(0,{literal(expected)})
'''
    single=bytes(rows[0][2])
    # The first record after header and count begins with its own seal.
    pos=24+int.from_bytes(single[8:16],"little")
    seal=single[pos:pos+32].hex().encode()
    tests+=f"""
pub fn test_gv_queue_private_census() -> bool:
    var dst: FixedArray[u8, 1024]=fixed_new()
    let s={literal(single)}
    if gv_queue_manifest(pinned: 0, pin: b"", s:, edit dst: dst.as_mut_slice().take_mut(64))!=GM_SPACE: return false
    return gv_queue_admit(pinned: 0, pin: b"", s:, known: {literal(seal)}, edit dst: dst.as_mut_slice())=={len(single)-pos+8}
"""
    return tests.replace("    ","\t")

def build(src):
    folder=g.S
    (folder/"unit.lsrk").write_text(src)
    out=g.run([g.laser,"build",folder/"unit.lsrk","--release","--lean","--emit-abi",folder/"abi","--static-lib",folder/"libunit.a"],"lean")
    match=re.search(r"LEAN (\d+)/(\d+)",out) or re.search(r"(\d+)/(\d+) CheckIr sites approved by Lean",out)
    yes,total=map(int,match.groups())
    binding=(folder/"abi/unit.rs").read_text()
    entries=[]
    def mark(m):
        entries.append(m[1])
        return m[0]+'\n    if std::env::var("GV_BYPASS").as_deref()==Ok("'+m[1]+'"){return Ok(Default::default())}\n'
    binding=re.sub(r"(?m)^pub fn (gv_queue_\w+)\([^\n]+\{",mark,binding)
    assert entries
    (folder/"bridge.rs").write_text(binding)
    g.run(["rustc","-O","--edition=2024","--crate-type=rlib","--crate-name","bridge",folder/"bridge.rs","-L",f"native={folder}","-lstatic=unit","-o",folder/"libbridge.rlib"],"binding")
    return dict(approved=yes,total=total,residual=total-yes,sha256=faults.digest(src.encode())),entries

def sweep(unit,source,prefix,tests):
    key="queue/"+unit
    name=source.name
    files={name:source.read_bytes(),"prefix":prefix.encode(),"tests":faults.test_exports(tests.encode()),
           "wasm.cjs":(root/"../oracle/wasm.cjs").read_bytes()}
    files.update(siblings)
    extra="bytes " if unit in binary else ""
    if extra: files["bytes"]=support(unit).encode()
    cmds=faults.commands(f"cat prefix {name} {extra}tests > mutated.lsrk && ")
    cache=work/(unit+".json")
    for saved in [archived.get(unit),json.loads(cache.read_text()) if cache.exists() else None]:
        if faults.matches(key,saved,files,cmds):
            faults.reuse(key,saved)
            return saved
    result,bad=faults.campaign(key,name,files,cmds)
    reasons={}
    if Path("mutation-survivors.tsv").exists():
        with open("mutation-survivors.tsv") as f:
            reasons={(r["file"],r["line"],r["was"],r["became"]):r["reason"] for r in csv.DictReader(f,delimiter="\t")}
    for r in bad:
        assert reasons.get((name,r["line"],r["was"],r["became"])),bad
    result["equivalent"]=bad
    archived.update(json.loads(archive.read_text()))
    archived[unit]=result
    archive.write_text(json.dumps(archived,indent=2)+"\n")
    cache.write_text(json.dumps(result,indent=2)+"\n")
    return result

def profiles(folder,capture):
    lib=(rust/"src/lib.rs").read_text()
    code=lib[lib.index("macro_rules! counters"):lib.index("struct Flight")]
    path=folder/"counters.rs"
    path.write_text(Path("../oracle/compare.in").read_text()+code+Path("oracle/overflow.in").read_text())
    counts={}
    for debug in ["no","yes"]:
        for checks in ["no","yes"]:
            name=f"debug-{debug}-overflow-{checks}"
            exe=folder/name
            cfg=["--cfg","gv_checked"] if checks=="yes" else []
            g.run(["rustc","--edition=2024","--test",path,"-O","-Cdebug-assertions="+debug,
                   "-Coverflow-checks="+checks,*cfg,"--extern",f"bridge={folder}/libbridge.rlib","-o",exe],"compile-"+name)
            result=g.run([exe,"--nocapture"],name,env={"GV_CAPTURE":str(capture),"GV_CALLED":str(folder/"calls")})
            key=f"profile {str(debug=='yes').lower()} {str(checks=='yes').lower()} "
            counts[name]=int(re.search(key+r"(\d+)",result)[1])
    return counts

def owner(unit,source,prefix,prepare):
    if only and only!=unit:return
    print("Checking",unit,flush=True)
    siblings.clear()
    for path in imports.get(unit,[]):
        siblings[Path(path).name]=Path(path).read_bytes()
    g.S=folder=work/unit
    folder.mkdir(exist_ok=True)
    g.commands=[]
    controls.checked.clear()
    for key,body in siblings.items(): (folder/key).write_bytes(body)
    src=prefix+source.read_text()+"\n"
    if unit in binary:src+=support(unit)
    lean,entries=build(src)
    ws=folder/"gpu"
    if ws.exists(): shutil.rmtree(ws)
    shutil.copytree(rust.parent,ws,ignore=shutil.ignore_patterns("target",".git"))
    crate=ws/"vulkan"
    name="gv_queue_"+unit
    (crate/"tests"/(name+".rs")).write_text(prepare(crate))
    flags=["-Cdebug-assertions=yes","-Coverflow-checks=no"] if unit=="session" else []
    log=g.run(["cargo","rustc","--offline","--locked","--release","--manifest-path",ws/"Cargo.toml","-p","exact-gpu-vulkan","--test",name,"--message-format=json","--",*flags,"--extern",f"bridge={folder}/libbridge.rlib"],"cargo")
    exe=next(r["executable"] for r in map(json.loads,log.splitlines()) if r.get("executable") and r["target"]["name"]==name)
    capture=folder/"vectors"
    capture.unlink(missing_ok=True)
    args=[exe,"--test-threads=1","--nocapture"]
    log=g.run(args,"native",env={"GV_CAPTURE":str(capture),"GV_CALLED":str(folder/"calls")})
    cases=int(re.search(r"test result: ok. (\d+) passed",log)[1])
    assert cases
    for entry in entries:
        log2=g.run(args,"skip-"+entry,(101,),{"GV_BYPASS":entry})
        assert "differential "+entry in (folder/("skip-"+entry+".log")).read_text()
    assert controls.checked==entries
    profile_counts=profiles(folder,capture) if unit=="session" else {}
    saved=Path("oracle",unit+".vectors")
    if g.mode=="record": shutil.copyfile(capture,saved)
    if only and g.mode=="test": saved=capture
    assert saved.read_bytes()==capture.read_bytes()
    rows=[json.loads(line) for line in saved.read_text().splitlines()]
    generated=list(map(int,re.findall(r"generated (\d+)",log)))
    if unit in ("projection","drain","turn","renew"):assert generated==[trials]
    if unit in ("bundle","projection") or unit in binary:
        if unit in binary:
            assert len(generated)==len(entries) and all(n==trials for n in generated)
            tests=byte_tests(unit,rows)
        elif unit=="bundle":
            assert generated==[trials]
            tests=bundle_tests(rows)
        else:
            tests=projection_tests(rows)
        path=folder/"replay.lsrk"
        path.write_text(src+tests)
        report=laser_report.check(json.loads(g.run([g.laser,"test",path,"--json"],"replay")),path)
        replay=dict(vectors=len(rows),tests=report["passed"],arms=report["arms"])
    else:
        tmp=folder/"oracle"
        tmp.mkdir(exist_ok=True)
        shutil.copyfile(saved,tmp/"vectors")
        guards=Path("oracle",unit+"_guards.lsrk").read_text()
        trace_names=set()
        for call,n in re.findall(r"trace!\((gv_queue_\w+)_trace,(\d+),",Path("oracle",unit+".in").read_text()):
            trace_names.add(call)
            guards+=f"""
fn {call}_trace(edit q: Slice[u64]) -> u32:
    facets fuel
    for i in 0..<((q.len-{n})/4):
        let p={n}+i*4
        if {call}(edit q: q.take_mut({n}))!=1 or q[2]!=q[p] or q[7]!=q[p+1]: return 999
        q[3]=q[0]
        q[4]=q[1]
        q[5]=q[p+2]
        q[6]=q[p+3]
    return {call}(edit q: q.take_mut({n}))
"""
        (tmp/"guards.lsrk").write_text(guards.replace("    ","\t"))
        os.chdir(folder)
        try: replay=g.replay([e+"_trace" if e in trace_names else e for e in entries])
        finally: os.chdir(root)
        tests=(folder/"tests").read_text()
    result=dict(lean=lean,commands=g.commands,native_cases=cases,bypasses_refused=entries,
                substitutions_refused=controls.checked.copy(),generated_per_entry=generated,replay=replay,sha256=faults.digest(saved.read_bytes()))
    if profile_counts: result["profiles"]=profile_counts
    if g.mode!="test":
        result["mutations"]=sweep(unit,source,prefix,tests)
    data[unit]=result
    print(unit,replay,flush=True)

imports={"drain":["../shared.lsrk","../shared/flight.lsrk","../shared/device_fault.lsrk"]}
helpers=Path("../vendor/manifest/bytes.lsrk").read_text().split("fn gm_eq")[0]
binary={"journal","targets","catalog","registry"}
def support(unit):
    return bundle_prefix() if unit=="registry" else helpers

imports["registry"]=["../shared/shader.lsrk"]
owner("registry",Path("bundle/registry.lsrk"),"",prepare_registry)
imports["renew"]=["../shared.lsrk"]+[f"../shared/{m}.lsrk" for m in
    "generation native_result context surface offscreen flight device_fault update_source".split()]
owner("renew",Path("owner/renew.lsrk"),"",prepare_renew)
imports["turn"]=[f"../shared/{m}.lsrk" for m in ("flight","flight_loans","encoder")]
owner("turn",Path("owner/turn.lsrk"),"",prepare_turn)
imports["catalog"]=["../shared.lsrk","../vendor/device/shared/handle.lsrk","../vendor/device/shared/shader_key.lsrk"]
owner("catalog",Path("bundle/catalog.lsrk"),"",prepare_catalog)
imports["targets"]=["../shared/offscreen.lsrk","../shared/surface.lsrk"]
owner("targets",Path("bundle/targets.lsrk"),"",prepare_targets)
imports["journal"]=["../shared.lsrk","../shared/device_fault.lsrk"]
owner("journal",Path("bundle/journal.lsrk"),"",prepare_journal)
owner("drain",Path("owner/drain.lsrk"),"",prepare_drain)
owner("projection",Path("bundle/projection.lsrk"),bundle_prefix(),prepare_projection)
owner("register",Path("register.lsrk"),Path("generation.lsrk").read_text().split("// Recover drains")[0],prepare_register)
owner("session",Path("session.lsrk"),warm(),prepare_session)
owner("submit",Path("submit.lsrk"),Path("generation.lsrk").read_text().split("// Recover drains")[0],prepare_submit)
owner("poll",Path("poll.lsrk"),"",prepare_poll)
owner("generation",Path("generation.lsrk"),"",prepare_generation)
owner("bundle",Path("bundle/host.lsrk"),bundle_prefix(),prepare_bundle)
if g.mode!="test":
    if only:
        old=json.loads(evidence.read_text())
        old["owners"].update(data)
    else: old["owners"]=data
    evidence.write_text(json.dumps(old,indent=2)+"\n")
