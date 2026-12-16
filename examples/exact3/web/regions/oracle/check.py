from pathlib import Path
from laser_report import complete
import focused
import json, os, platform, re, shutil, subprocess as sp, sys, tempfile

env=os.environ
mode=sys.argv[1] if len(sys.argv)>1 else "check"
if mode not in {"fast","check","strict","harvest","verify","replay","bench","boundaries","paths","session","bypass"}:
    raise SystemExit("usage: ./check.sh [check|strict|harvest|verify|replay|bench|boundaries|paths|session|bypass]")
if mode not in ("fast","replay","boundaries") and not env.get("RUST_TREE"):
    raise SystemExit("Set RUST_TREE to the pinned Exact3 workspace")
strict=mode=="strict"
if strict: mode="check"
if mode in ("check","bypass","session"):
    import integrate
    integrate.check_bindings(integrate.source_bindings())
laser=env["LASER"]
root=Path(env.get("RUST_TREE",".")).resolve()
web=root/"web/src"
work=Path(env["TMPDIR"]).resolve()
vectors=Path("oracle/vectors.tsv")

def run(*cmd,**kw):
    p=sp.run(cmd,stdout=sp.PIPE,text=True,**kw)
    if p.returncode:
        print(p.stdout[:3000],file=sys.stderr)
        p.check_returncode()
    return p.stdout

def original(file, start):
    s=(web/file).read_text()
    i=s.index(start)
    return s[i:s.index("\n}",i)+2].replace("pub(super) ","").replace("pub(crate) ","")+"\n"

def reference():
    return original("regions/loader.rs","pub(super) fn loader_from(")

def harvest(d):
    program=reference()+f'const TESTS:&str=include_str!("{web}/regions_continuation_tests.rs");\n'
    (d/"oracle.rs").write_text(program+Path("oracle/vectors.rs").read_text())
    run("rustc","--edition=2021","-O",d/"oracle.rs","-o",d/"oracle")
    result=run(d/"oracle")
    if mode=="harvest":
        vectors.write_text(result)
    assert result==vectors.read_text(),"Rust vectors changed"

def literal(s):
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else '\\x%02x'%c for c in bytes.fromhex(s))+'"'

def tests():
    import replay as cases
    yield from cases.replay(json.loads(Path("oracle/regions.json").read_text()))
    if Path("oracle/ownership.lsrk").exists():
        yield from re.split(r"(?=^pub fn test_web_regions_)",Path("oracle/ownership.lsrk").read_text(),flags=re.M)
    yield """pub fn test_web_regions_loader_misuse() -> bool:
	var dst: FixedArray[u8,1]=fixed_new()
	var info: FixedArray[u32,1]=fixed_new()
	if web_regions_loader_from(src: b"/*region.data*/ab/*region.kernel*/", kernel: b"", data: b"", hints: b"", row: b"", present: false, redirects: false, edit dst: dst.as_mut_slice(), edit detail: info.as_mut_slice())!=-1: return false
	return web_regions_loader_from(src: b"\\xff", kernel: b"", data: b"", hints: b"", row: b"", present: false, redirects: false, edit dst: dst.as_mut_slice(), edit detail: info.as_mut_slice())==-2
"""
    yield from focused.page_cases(json.loads(Path("oracle/regions.json").read_text()))
    for n,line in enumerate(vectors.read_text().splitlines()):
        kind,src,data,hints,row,present,redirects,detail,text=line.split("\t")
        kernel="K" if kind=="overlap" else "/kernel.js"
        size=len(text)//2
        expect=size if detail=="0" else -3
        case=f'''pub fn test_web_regions_{kind}_{n}() -> bool:
	var dst: FixedArray[u8,512]=fixed_new()
	var info: FixedArray[u32,1]=fixed_new()
	let rc=web_regions_loader_from(src: {literal(src)}, kernel: b"{kernel}", data: {literal(data)}, hints: {literal(hints)}, row: {literal(row)}, present: {present}, redirects: {redirects}, edit dst: dst.as_mut_slice(), edit detail: info.as_mut_slice())
	return rc=={expect} and info[0]=={detail} and dst.as_slice().eq_at(0,{literal(text)})
'''

        yield case
        yield case.replace("web_regions_loader_from(","web_regions_page_replay(").replace("test_web_regions_","test_web_regions_page_")

def stage(d):
    shutil.copyfile(env.get("WEB_TYPES","../types.lsrk"),d/"types.lsrk")
    peers=Path(env.get("REGIONS_PEERS",".."))
    for name in ("plan_view","file_map"):
        shutil.copy(peers/"shared"/(name+".lsrk"),d)
    active=peers/"active"
    plan=active/"vendor"/"plan"
    walk=[plan/(name+".lsrk") for name in ("types","entry","reader","code/layout","code/decode")]
    auth=(active/"auth.lsrk").read_text()
    index=auth[auth.index("fn web_active_index("):].split("\n\n",1)[0]
    # Keep validation in the same module as the plan reader for no_alloc.
    text=(active/"vendor/base/text.lsrk").read_text()
    validate=text[text.index("pub fn base_scalar("):text.index("// Case data")]
    (d/"walk.lsrk").write_text(validate.replace("@export_abi\n","").replace("pub fn ","fn ")+"\n"+
        index+"\n"+"\n".join(p.read_text() for p in [*walk,active/"walk.lsrk"]))
    for f in Path("vendor").glob("*/*.lsrk"):
        shutil.copy(f,d/'routing_bytes.lsrk' if f.parent.name=='routing' else d)
    policy=(d/"chunk_policy.lsrk").read_text()
    imports=('from "types.lsrk" import WebChunkCapabilities\n'
             'from "text.lsrk" import base_validate, base_compare\n'
             'from "digest.lsrk" import base_sha256\n'
             'from "codec.lsrk" import base_decode64, base_encode64\n')
    (d/"chunk_policy.lsrk").write_text(imports+policy)
    src="\n".join(p.read_text() for p in sorted(Path(".").glob("*.lsrk")))
    headers=re.findall(r"^from .*$",src,re.M)
    src="\n".join(headers)+"\n"+re.sub(r"^from .*\n","",src,flags=re.M)
    # Duplicate declarations used to silently shadow earlier definitions.
    names=re.findall(r"^(?:pub )?(?:fn|record|sum|const) (\w+)",src,re.M)
    assert len(set(names))==len(names),[x for x in names if names.count(x)>1]
    for line in src.splitlines():
        if line.startswith("const "): continue
        assert not re.search(r"\.eq_at\([^,]+,\s*(?!b\")|Slice\[i64\]|\bf32\b|FixedArray\[",line),line
    return src

def replay(d,src,wasm=False,subset=None):
    f=d/"replay.lsrk"
    code=src+"\n"+"\n".join(tests())
    if subset:
        code=focused.reachable(src,focused.select(subset,list(tests())))
        f.write_text(code)
        return {"passed":focused.wasm(f,code)}
    f.write_text(code)
    r=complete(json.loads(run(laser,"test",f,"--json","--native-timeout-ms","3600000")),f)
    assert r["ok"] and r["passed"] and not r["fuel_exhausted"]
    if wasm:
        names=re.findall(r"^pub fn (test_web_regions_\w+)",code,re.M)
        args=[item for name in names for item in ("--wasm-export","laser_"+name)]
        run(laser,"build",f,"--lean","--release","--target=wasm32",*args,"-o",d/"tests.wasm")
        r["wasm_passed"]=int(run("node","oracle/wasm.mjs",d/"tests.wasm"))
        assert r["wasm_passed"]==r["passed"]==len(names)
    return r

def build(d,src):
    f=d/"regions.lsrk"
    f.write_text(src)
    cmd=[laser,"build",f,"--release","--lean","--json"]
    r=json.loads(run(*cmd,"--static-lib",d/"libregions.a","--emit-abi",d/"abi"))
    w=json.loads(run(*cmd,"--target=wasm32","-o",d/"regions.wasm"))
    assert r["ok"] and w["ok"]
    return dict(command="laser build regions.lsrk --release --lean --static-lib libregions.a --emit-abi abi + --target=wasm32",
                approved=r["lean_approved"],residual=r["lean_total"]-r["lean_approved"],wasm_bytes=w["wasm_bytes"])

def main(d):
    src=stage(d)
    if mode=="boundaries":
        cases=sorted(Path("repro").glob("*.lsrk"))
        test=d/"boundaries.lsrk"
        test.write_text(src+"\n"+"\n".join(f.read_text() for f in cases))
        result=complete(json.loads(run(laser,"test",test,"--json","--native-timeout-ms","3600000")),test)
        assert result["ok"] and result["passed"]==len(cases) and not result["fuel_exhausted"]
        print(result)
        return
    if mode=="fast":
        print(replay(d,src,subset=env["REGIONS_SWEEP_FILE"])["passed"])
        return
    if mode=="replay":
        print(replay(d,src))
        return
    print(run("python3","../../base/refresh.py","vendor/base").splitlines()[-1])
    harvest(d)
    if mode in ("check","harvest"):
        import integrate
        rows=integrate.harvest()
        file=Path("oracle/regions.json")
        if mode=="harvest":
            file.write_text(json.dumps(rows,ensure_ascii=False,indent=1)+"\n")
            return
        assert json.loads(file.read_text())==rows
    ev=dict(compiler=env["K_PIN"],exact3=env["EXACT3_PIN"],rustc=run("rustc","--version").strip(),host=platform.platform())
    if mode=="check":
        ev["stock"]=integrate.stock()
        (work/"stock.json").write_text(json.dumps(ev,indent=2)+"\n")
    if mode in ("check","verify","paths"):
        import paths
        paths.compare(d,web,src,build,run,ev)
        if mode=="paths": return
    ev["rung1"]=build(d,src)
    if mode in ("check","verify","bypass"):
        import loader_probe
        ev["loader_probe"]=loader_probe.compare(d,reference(),run)
    if mode=="bypass":
        import bypass
        ev["skip_probe"]=bypass.run(d)
        Path("bypass.json").write_text(json.dumps(ev,indent=2)+"\n")
        if set(ev["skip_probe"]["early_return"].values()) & {"unchanged","not_reached"}:
            raise SystemExit("Skipped K entry undetected or unexercised. See bypass.json")
        return
    if mode=="session":
        import integrate
        args=integrate.install(d)
        result=integrate.suite("session-retry",["-p","exact-session-web"],**args)
        ev["rung3"]={"exact-session-web":result}
        ev["temporary_path_bytes"]=len(os.fsencode(Path(env["REGIONS_TEST_TMP"]).resolve()))
        Path("session.json").write_text(json.dumps(ev,indent=2)+"\n")
        if result["code"] or not result["passed"]: raise SystemExit(1)
        return
    if mode=="bench":
        (d/"bench.rs").write_text(reference()+Path("oracle/bench.rs").read_text())
        run("rustc","--edition=2021","-O",d/"bench.rs","-L",d,"-lstatic=regions","-o",d/"bench")
        output=run(d/"bench")
        print(output,end="")
        Path("baseline.csv").write_text(output)
        return
    program=reference()
    program+='mod routes {\npub '+original("routes.rs","pub(crate) fn select_template(")+"}\n"
    program+=original("regions/loader.rs","pub(super) fn loader_template(")
    for filename,name in [("region_cold.rs","digest"),("region_cold.rs","sri"),("literal_regions.rs","overlaps")]:
        program+=original(filename,"pub(super) fn "+name+"(")
    (d/"generate.rs").write_text(program+Path("oracle/generate.rs").read_text())
    run("rustc","-O","--edition=2021",d/"generate.rs","-L",d,"-lstatic=regions","-o",d/"generate")
    generated,overlapping=map(int,run(d/"generate").split())
    assert generated>=1000000
    result=replay(d,src,True)
    result["shared_slash_inputs"]=overlapping
    result["generated_per_entry"]=generated
    result["generated_entries"]=["sri","overlap","template","loader_from","loader_template"]
    import mutations
    result["refused"]=mutations.check(src,d,list(tests()))
    result["rust_oracle_rows"]=len(json.loads(Path("oracle/regions.json").read_text()))
    result["rust_harvest"]="cargo test --offline --locked --no-fail-fast -p exact-static-web --lib web_regions_harvest"
    result.update(command="rustc -O oracle.rs && oracle + laser test replay.lsrk --json + node oracle/wasm.mjs tests.wasm",vectors=len(vectors.read_text().splitlines()))
    ev["rung2"]=result
    if mode=="check":
        (work/"verified.json").write_text(json.dumps(ev,indent=2)+"\n")
        ev["rung3"]=integrate.integrated(d)
        ev["regressions"]=integrate.differences(ev["stock"],ev["rung3"])
        ev["rung3_passed"]=all(not r["code"] and r["passed"] for r in ev["rung3"].values())
        (work/"comparison.json").write_text(json.dumps(ev,indent=2)+"\n")
        ev["runtime_seed"]=integrate.runtime_seed(d)
        import bypass
        ev["skip_probe"]=bypass.run(d)
        Path("bypass.json").write_text(json.dumps({key:ev[key] for key in ("compiler","exact3","rustc","host","rung1","loader_probe","skip_probe")},indent=2)+"\n")
    print(json.dumps(ev,indent=2))
    report="evidence.json" if mode=="check" else "verify.json"
    (work/report).write_text(json.dumps(ev,indent=2)+"\n")
    Path(report).write_text(json.dumps(ev,indent=2)+"\n")

    if set(ev.get("skip_probe",{}).get("early_return",{}).values()) & {"unchanged","not_reached"}:
        raise SystemExit("Skipped K entry undetected or unexercised. See evidence.json")
    if ev.get("regressions"):
        raise SystemExit("Rust comparison failed: "+str(ev["regressions"]))
    if ev.get("rung3_passed") is False:
        print("Same suite counts and failing names as stock Rust. Rung 3 FAILED.",flush=True)
        if strict: raise SystemExit(1)

with tempfile.TemporaryDirectory(dir=work) as temp:
    main(Path(temp))
