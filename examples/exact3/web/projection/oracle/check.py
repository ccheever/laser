import hashlib, json, os, platform, re, shlex, subprocess, sys
from pathlib import Path

env = os.environ
work = Path(env["TMPDIR"])
laser = env["LASER"]
mode = (sys.argv[1:] or ["check"])[0]
report = dict(host=platform.platform(), compiler_pin=env["K_PIN"], rust_pin=env["EXACT3_PIN"])
stage = report["rung1"] = {"commands":[]}

def run(*args, reject=False):
    command = shlex.join(list(map(str, args)))
    for name in ("LASER","TMPDIR","RUST_TREE","CARGO_TARGET_DIR"):
        if env.get(name):
            command = command.replace(env[name], "$"+name)
    stage["commands"].append(command)
    print(command, flush=True)
    r = subprocess.run(args, capture_output=True, text=True)
    if bool(r.returncode) != reject or (reject and not r.stdout.strip()):
        detail=(r.stdout+r.stderr)[-2400:]
        for name in ("TMPDIR","CARGO_TARGET_DIR","RUST_TREE","HOME"):
            if env.get(name): detail=detail.replace(env[name],"$"+name)
        raise RuntimeError(detail)
    return r.stdout

def reference():
    rust = Path(env["RUST_TREE"])
    report["rustc"] = run("rustc","--version").strip()
    assert report["rustc"].split()[1] in (rust/"rust-toolchain.toml").read_text()
    body = (rust/"web/src/projection.rs").read_text()
    asset=(rust/"web/src/slider.js").read_bytes()
    text=re.search(r'WEB_PROJECTION_SLIDER: Slice\[u8\]=b(.*)',Path("document.lsrk").read_text())[1]
    assert bytes(text[1:-1],"ascii").decode("unicode_escape").encode()==asset
    stage["slider_bytes"]=len(asset)
    cold=body[body.index("    let text_reader ="):body.index("    let reset = if pressable")]
    mount=body[body.index("    if *live && matches!(node.node_type"):body.index("    let mut attrs = if *live")]
    env["COLD_REFERENCE"]=str(work/"cold_reference.rs")
    Path(env["COLD_REFERENCE"]).write_text("{"+cold+mount+"}")
    run("rustc","--edition=2021","-O","oracle/controls.rs","-o",work/"controls")
    cases=run(work/"controls")
    path=Path("oracle/controls.tsv")
    if mode in ("harvest","capture"): path.write_text(cases)
    assert path.read_text()==cases
    stage["control_cases"]=len(cases.splitlines())
    start=body.index("pub(crate) fn enclosing_arm(")
    stop=body.index("#[cfg(test)]",start)
    env["ROUTE_REFERENCE"]=str(work/"route_reference.rs")
    Path(env["ROUTE_REFERENCE"]).write_text(body[start:stop])
    run("rustc","--edition=2021","-O","oracle/routes.rs","-o",work/"routes")
    rows=run(work/"routes")
    path=Path("oracle/routes.tsv")
    if mode=="harvest": path.write_text(rows)
    assert path.read_text()==rows
    stage["route_cases"]=len(rows.splitlines())
    parts = [re.search(r"(?ms)^pub\(crate\) fn "+name+r"\(.*?^\}",body)[0]
             for name in ("escape","record_region_link")]
    parts.append(re.search(r"(?m)^pub\(crate\) const RESET: .*",body)[0])
    env["REFERENCE"] = str(work/"reference.rs")
    Path(env["REFERENCE"]).write_text("\n".join(parts)+"\n")
    run("rustc","--edition=2021","-O","oracle/harvest.rs","-o",work/"harvest")
    actual = run(work/"harvest")
    vectors = Path("oracle/vectors.tsv")
    if mode=="harvest":
        vectors.write_text(actual)
    assert actual==vectors.read_text(), "Rust projection vectors changed"
    stage.update(vectors=len(actual.splitlines()),sha256=hashlib.sha256(actual.encode()).hexdigest())

def literal(s):
    return 'b"'+''.join('\\x'+s[i:i+2] for i in range(0,len(s),2))+'"'

def replay():
    checks = []
    for line in Path("oracle/vectors.tsv").read_text().splitlines():
        source, raw, escaped, href = line.split("\t")
        if source=="reset":
            calls = [("reset","",escaped)]
        else:
            calls = [("escape",", text: "+literal(raw),escaped),
                     ("record_region_link",", href: "+literal(raw),href)]
        for name, args, val in calls:
            n = len(val)//2
            call = "web_projection_"+name+"(edit dst: buf.as_mut_slice().take_mut({})"+args+")"
            batch = []
            batch.append(f"if {call.format(n)}!={n}: return false")
            if n:
                batch.append(f"if not buf.as_slice().eq_at(0,{literal(val)}): return false")
                batch.append(f"if {call.format(n-1)}!=-1: return false")
            checks.append("\n\t".join(batch))
    tests = []
    for i in range(0,len(checks),16):
        tests.append(f"pub fn test_web_projection_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar buf: FixedArray[u8, 512]=fixed_new()")
        tests.extend("\t"+x for x in checks[i:i+16])
        tests.append("\treturn true\n")
    import struct
    controls=b"".join(struct.pack("<BBBHH",*map(int,line.split())) for line in Path("oracle/controls.tsv").read_text().splitlines())
    assert controls
    tests.append("pub fn test_web_projection_controls() -> bool:\n\tfacets no_gc, fuel\n\treturn web_projection_control_rows("+literal(controls.hex())+")")
    rows=bytes(map(int,Path("oracle/routes.tsv").read_text().split()))
    assert len(rows)%8==0 and rows
    tests.append("pub fn test_web_projection_route_rows() -> bool:\n\tfacets no_gc, fuel\n\treturn web_projection_route_cases("+literal(rows.hex())+")")
    return "\n".join(tests)

def prepare():
    version = max(p.name for p in Path("../../base/snapshot").iterdir() if p.is_dir() and p.name.isdigit())
    base = Path("vendor/base",version,"text.lsrk")
    assert base.read_bytes()==Path("../../base/snapshot",version,"text.lsrk").read_bytes()
    stage["base"]=version
    # Use the producer's order and complete dependencies, including
    # the image writers, Kernel schema, contract and sanitize modules.
    import runpy
    here=Path.cwd()
    directory=work.resolve()
    try:
        os.chdir("../nodes")
        producer=runpy.run_path("oracle/stage.py")
        producer["stage_modules"](directory)
        graph=producer["sources"]()
    finally:
        os.chdir(here)
    assert base.read_bytes()==(work/"text.lsrk").read_bytes()
    (work/"webnodes.lsrk").write_text(graph)
    stage["nodes_sha256"]=hashlib.sha256(graph.encode()).hexdigest()
    import shutil
    shutil.copy("../shared/plan_view.lsrk",work)
    stage["plan_view_sha256"]=hashlib.sha256((work/"plan_view.lsrk").read_bytes()).hexdigest()
    from painted import active_module
    active=active_module()
    (work/"webactive.lsrk").write_text(active)
    stage["active_sha256"]=hashlib.sha256(active.encode()).hexdigest()
    src = work/"projection.lsrk"
    lines=[line for p in sorted(Path(".").glob("*.lsrk")) for line in p.read_text().splitlines()]
    src.write_text("\n".join(sorted(lines,key=lambda line:not line.startswith("from ")))+"\n")
    return src

def test(src, reject=False):
    result = json.loads(run(laser,"test",src,"--native-timeout-ms","3600000","--json",reject=reject))
    from entries import complete
    complete(result,src)
    if reject:
        assert not result["ok"] and result["failed"]>0
    else:
        assert result["ok"] and result["passed"]==src.read_text().count("pub fn test_")>0
        assert result["arms"]==["native-o3","native-asan-ubsan","pilot"]
        stage.update(passed=result["passed"],arms=result["arms"])
        stage["test_report_version"]=result["test_report_version"]
        print(result["passed"],"tests",result["arms"],flush=True)

def check():
    global stage
    if mode=="mixed":
        report["rustc"]=run("rustc","--version").strip()
        from mixed import mixed
        env["BINDINGS"]=str(work/"projection.rs")
        mixed(run,work,report)
        return
    if mode=="stock":
        report["rustc"]=run("rustc","--version").strip()
        from stock import linked
        env["BINDINGS"]=str(work/"projection.rs")
        linked(run,work,stage)
        return
    src = prepare()
    if mode=="probe":
        print(run(laser,"check",src))
        return
    if mode not in ("replay","k","stage","faults"):
        reference()
    if mode=="capture": return
    combined = work/"replay.lsrk"
    fixtures = replay()+"\n"+"\n".join(p.read_text() for p in sorted(Path("oracle").glob("*.lsrk")))
    from painted import replay as painted_vectors
    fixtures+="\n"+painted_vectors()
    combined.write_text(src.read_text()+"\n"+fixtures)
    if mode=="stage": return
    if mode=="faults":
        from faults import seeded
        print(seeded(laser,run,work,src.read_text(),fixtures))
        return
    if mode in ("harvest","replay"):
        test(combined)
        return
    for target in ("native64","wasm32"):
        r = json.loads(run(laser,"verify",src,"--target="+target,"--lean","--json"))
        assert r["ok"] and r["verification_mode"]=="lean4"
        a = r["lean_approved_sites"]
        stage[target]=dict(approved=a,residual=r["lean_total_sites"]-a)
    run(laser,"build",src,"--release","--lean","--emit-abi",work,"--static-lib",work/"libprojection.a")
    run(laser,"build",src,"--release","--lean","--target=wasm32","-o",work/"projection.wasm")
    stage = report["rung2"] = {"commands":[]}
    env["BINDINGS"]=str(work/"projection.rs")
    if mode!="k":
        run("rustc","-O","--edition=2021","oracle/compare.rs","-L",work,"-lstatic=projection","-o",work/"compare")
        if mode=="bench":
            result=json.loads(run(work/"compare","bench"))
            print(result)
            Path("baseline.json").write_text(json.dumps(result,indent=2)+"\n")
            return
        stage["generated_per_writer"]=int(run(work/"compare"))
        assert stage["generated_per_writer"]>=1_000_000
        from bypass import detect
        stage["bypass_refusals"]=detect(work,run)
    stage["wasm_calls"]=int(run("node","oracle/wasm.mjs",work/"projection.wasm"))
    test(combined)
    from faults import seeded
    stage["mutation_witnesses"]=seeded(laser,run,work,src.read_text(),fixtures)

try:
    check()
    report["ok"]=True
except Exception as exc:
    report.update(ok=False,error=str(exc))
    raise
finally:
    if mode in ("mixed","stock"):
        Path(mode+".json").write_text(json.dumps(report,indent=2)+"\n")
    if mode=="check":
        Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
