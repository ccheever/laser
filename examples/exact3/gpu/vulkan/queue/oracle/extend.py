"""Run each additional owner in isolation, preserving the lead's snapshot oracle."""
import json, os, re, shutil, sys, csv
from pathlib import Path

sys.path.insert(0, str(Path("../oracle").resolve()))
import group as g
import fault_run as faults
import laser_report

root=Path.cwd()
work=g.S
rust=g.rust/"gpu/vulkan"
evidence=Path("evidence.json")
old=json.loads(evidence.read_text())
archive=Path("oracle/sweeps.json")
archived=json.loads(archive.read_text()) if archive.exists() else {}
data={}

def traces(body):
    return Path("../oracle/compare.in").read_text()+"\nmod controller {\n"+Path("oracle/trace.in").read_text()+body+"\n}\n"

def prepare_submit(crate):
    lib=(crate/"src/lib.rs").read_text()
    enc=(crate/"src/encode.rs").read_text()
    body=lib[lib.index("    fn submit_work("):lib.index("    /// Runs one frame")]
    work=enc[enc.index("#[derive(Debug, PartialEq, Eq)]\npub(super) enum Work"):enc.index("/// Returns a valid 16-byte")]
    work=work[:work.index("pub(super) fn classify")]+work[work.index("fn records_commands"):]
    return traces(Path("oracle/submit.in").read_text().replace("// SUBMIT_BODY",body).replace("// WORK_BODY",work))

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
    return "mod controller {\n"+script+"\n}\n"

def bundle_prefix():
    path=Path("../vendor/manifest")
    seals=(rust/"baked-shaders.txt").read_text().splitlines()
    assert re.findall('GV_QUEUE_SEALS: Slice\\[u8\\]=b"([a-f0-9]+)"',Path("bundle/host.lsrk").read_text())==["".join(seals)]
    return "\n".join((path/(name+".lsrk")).read_text() for name in (path/"order").read_text().splitlines())+"\n"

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
    yes,total=map(int,re.search(r"(\d+)/(\d+) CheckIr sites approved by Lean",out).groups())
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
    cmds=faults.commands(f"cat prefix {name} tests > mutated.lsrk && ")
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
    archived[unit]=result
    archive.write_text(json.dumps(archived,indent=2)+"\n")
    cache.write_text(json.dumps(result,indent=2)+"\n")
    return result

def owner(unit,source,prefix,prepare):
    print("Checking",unit,flush=True)
    g.S=folder=work/unit
    folder.mkdir(exist_ok=True)
    g.commands=[]
    src=prefix+source.read_text()+"\n"
    lean,entries=build(src)
    ws=folder/"gpu"
    if ws.exists(): shutil.rmtree(ws)
    shutil.copytree(rust.parent,ws,ignore=shutil.ignore_patterns("target",".git"))
    crate=ws/"vulkan"
    name="gv_queue_"+unit
    (crate/"tests"/(name+".rs")).write_text(prepare(crate))
    log=g.run(["cargo","rustc","--offline","--locked","--release","--manifest-path",ws/"Cargo.toml","-p","exact-gpu-vulkan","--test",name,"--message-format=json","--","--extern",f"bridge={folder}/libbridge.rlib"],"cargo")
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
    saved=Path("oracle",unit+".vectors")
    if g.mode=="record": shutil.copyfile(capture,saved)
    assert saved.read_bytes()==capture.read_bytes()
    rows=[json.loads(line) for line in saved.read_text().splitlines()]
    generated=list(map(int,re.findall(r"generated (\d+)",log)))
    if unit=="bundle":
        assert generated==[1000000]
        tests=bundle_tests(rows)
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
                generated_per_entry=generated,replay=replay,sha256=faults.digest(saved.read_bytes()))
    if g.mode!="test":
        result["mutations"]=sweep(unit,source,prefix,tests)
    data[unit]=result
    print(unit,replay,flush=True)

owner("submit",Path("submit.lsrk"),Path("generation.lsrk").read_text().split("// Recover drains")[0],prepare_submit)
owner("poll",Path("poll.lsrk"),"",prepare_poll)
owner("generation",Path("generation.lsrk"),"",prepare_generation)
owner("bundle",Path("bundle/host.lsrk"),bundle_prefix(),prepare_bundle)
if g.mode!="test":
    old["owners"]=data
    evidence.write_text(json.dumps(old,indent=2)+"\n")
