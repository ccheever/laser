import shutil, os, json, platform, subprocess, sys
from pathlib import Path
from hashlib import sha256

HERE = Path.cwd()
API = HERE.parent
OUT = Path(os.environ["TMPDIR"]).resolve()
RUST = Path(os.environ.get("RUST_TREE", ".")).resolve()
LASER = os.environ["LASER"]
e = dict(host=platform.platform(), passed=False)
sys.path.insert(0,str(API/"oracle"))
from run import join as core_join
from imports import consumer, modules
sys.path.insert(0,str(HERE/'oracle'))
os.chdir(HERE)
os.environ["TMPDIR"]=str(OUT)
sys.modules.setdefault("gate",sys.modules[__name__])

def run(*cmd,cwd=HERE,env=None):
    return subprocess.check_output(cmd,text=True,cwd=cwd,env=env)

LINE_SERVICES = ("glyph_hash","line_holds","inline_cache")

def shared(names, suffix=""):
    return "".join((API/"shared"/(name+suffix+".lsrk")).read_text()+"\n" for name in names)

def join():
    # Keep private services beside the text functions they call.
    os.chdir(API)
    try:
        core = core_join()
    finally:
        os.chdir(HERE)
    return core+"\n"+"".join(Path(p).read_text()+"\n" for p in Path("SOURCES").read_text().splitlines())

def delivery(source, folder):
    # Both siblings name exactly the public closure selected by the lead.
    schema=(API/"shared.lsrk").read_text()
    private,fields,_=modules(schema)
    (folder/"exchange.lsrk").write_text(fields)
    shutil.copyfile(API/"shared/postings.lsrk",folder/"postings.lsrk")
    assert source.startswith(schema)
    body=Path("oracle/delivery.lsrk").read_text()+private+source[len(schema):]+shared(("shape_dispatch",))
    return consumer(body,fields,module="exchange.lsrk")

def portable():
    return join()+shared(LINE_SERVICES)+"".join(Path("oracle",p+".lsrk").read_text() for p in ("shape_abi","line_abi","adapter_ops","span","paged"))

def bridge():
    return delivery(portable(), OUT)

def dispatch_test():
    private,fields,_=modules((API/"shared.lsrk").read_text())
    body=shared(("shape_dispatch",),"_tests")+Path("vendor/base/text.lsrk").read_text()
    body+=Path("paragraph.lsrk").read_text()+Path("shaper.lsrk").read_text()
    return test(consumer(body+shared(("shape_dispatch",))+private,fields,module="exchange.lsrk"))

def rust(work=RUST, env=None, debug=False):
    # Bare rustc must receive object code (including on Apple arm64).
    # Leave cargo test's own release-link assertions unmodified.
    env = {**(os.environ if env is None else env), "CARGO_PROFILE_RELEASE_LTO":"false"}
    data = run("cargo","build","--offline","--locked",*([] if debug else ["--release"]),"-p","exact-layout",
               "--message-format=json", cwd=work,env=env)
    lib = next(Path(f) for d in map(json.loads,data.splitlines()) if d["reason"]=="compiler-artifact"
               and d["target"]["name"]=="exact_layout" for f in d["filenames"] if f.endswith(".rlib"))
    return ["--edition=2024",*([] if debug else ["-Copt-level=3","-Cpanic=abort"]),"--extern",f"exact_layout={lib}",
            *[f"-Ldependency={Path(f).parent}" for d in map(json.loads,data.splitlines()) for f in d.get("filenames",[]) if f.endswith(".rlib")]]

def vectors():
    fixture=OUT/"fixture.rs"
    text=(RUST/"layout/api/tests/line_records.rs").read_text()
    fixture.write_text(text.replace("#[test]\nfn ","pub fn ").replace("fn line(","pub fn line(")
                       .replace("let mut hash = LinesHash::default();","super::line_case(std::slice::from_ref(&record),1,false); let mut hash = LinesHash::default();")
                       .replace("let mut lookup = LineIntern::of(line(0..1_000));","super::line_case(&line(0..1_000),units,false); let mut lookup = LineIntern::of(line(0..1_000));")
                       .replace("let mut lookup = LineIntern::of(records);","super::line_case(&records,1,false); let mut lookup = LineIntern::of(records);")
                       .replace("line.encode_into","super::capture(line); line.encode_into"))
    private=(RUST/"layout/api/src/lines.rs").read_text()
    start=private.index("let interval =",private.index("fn a_lookup_takes_its_hash"))
    end=private.index("let polls =",start)
    with fixture.open("a") as f:
        f.write("pub fn mixed(){"+private[start:end]+"super::line_case(&records,1,false);}")
    os.environ["LINE_FIXTURE"]=str(fixture)
    run("rustc",*rust(),HERE/"oracle/check.rs","-o",OUT/"make",cwd=RUST)
    return run(OUT/"make")

def literal(data):
    return 'b"'+''.join(chr(92)+f'x{x:02x}' for x in data)+'"'

def words(row):
    return literal(b''.join(x.to_bytes(4,"little") for x in row))

def replay(data):
    from replay import records
    src=Path("oracle/replay.lsrk").read_text()+Path("oracle/records.lsrk").read_text()
    src+=Path("oracle/paged_tests.lsrk").read_text()
    src+=Path("oracle/span_tests.lsrk").read_text()
    src+=Path("oracle/audit.lsrk").read_text()+shared(LINE_SERVICES,"_tests")
    di=bi=0
    for i,line in enumerate(data.splitlines()):
        if line.startswith("{"):
            src+=records(json.loads(line),di,literal,words)
            di+=1
            continue
        if line.startswith("[["):
            v,text,result=json.loads(line)
            src+=f"\npub fn test_la_text_shape_{i}() -> bool:\n\treturn la_text_replay(raw: {words(v)}, text: {literal(text)}, expect: {words(result)})\n"
            continue
        keys=["x","y","height","used","a","b","w","h"]
        values=json.loads(line)
        assert len(values)==len(keys)
        args=", ".join(f"{k}: {v}" for k,v in zip(keys,values))
        src+=f"\npub fn test_la_text_bounds_{bi}() -> bool:\n\treturn la_text_bounds({args})\n"
        bi+=1
    return src

def test(source):
    path=OUT/"replay.lsrk"
    path.write_text(source)
    result=json.loads(run(LASER,"test",path,"--json"))
    assert result["ok"] and result["passed"]==source.count("pub fn test_")
    assert set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    assert result["test_report_version"]==2 and result["entry_errors"]==0
    entry,=result["entries"]
    assert entry["path"]==str(path) and entry["status"]=="complete"
    assert result["passed"]==len(entry["tests"])
    assert all(t["status"]=="passed" for t in entry["tests"])
    summary={k:result[k] for k in ("passed","failed","arms")}
    print(summary)
    return summary

def traced_binding():
    # Instrument the actual generated wrapper after a successful C ABI
    # status check, never the adapter or the calling probe.
    import re
    from perturb import change,controls,owner_hooks
    source=(OUT/"text.rs").read_text()
    counters=[]
    arms=[]
    def register(name):
        counter="SEEN_"+name.upper()
        counters.append(f"static {counter}: AtomicU32=AtomicU32::new(0);")
        arms.append(f'"{name}" => {counter}.swap(0,Ordering::Relaxed),')
        return counter
    def record(m):
        name,args=m[1],m[2]
        counter=register(name)
        op="op" if args.startswith("op:") else {"call":"v[0]", "from":"owned as u32"}.get(name,"0")
        return m[0]+f"\n    super::{counter}.fetch_or(1u32 << ({op}),core::sync::atomic::Ordering::Relaxed);"+change(name,op)
    source=re.sub(r"pub fn la_text_(\w+)\(([^\n]*?)\) -> Result[^\n]*\n(?:    .*\n)*?    LaserError::from_status\(st\)\?;",record,source)
    assert counters and len(counters)==source.count("pub fn la_text_")
    owners=owner_hooks((OUT/"owned.rs").read_text(),register)
    source+="\npub mod owned {\n"+owners+"\n}\n"
    path=OUT/"traced.rs"
    path.write_text(source+"\nuse core::sync::atomic::{AtomicU32,Ordering};\n"+"\n".join(counters)+
                    "\npub fn take(name:&str)->u32 {match name {\n"+"\n".join(arms)+'\n_=>panic!("unknown export")}}\n'+controls())
    return path

def binding(trace=False):
    lib=OUT/"libtext_k.rlib"
    run("rustc","--edition=2024","--crate-type=rlib","--crate-name=text_k","-Copt-level=3",
        traced_binding() if trace else OUT/"text.rs",f"-Lnative={OUT}","-lstatic=text",*(["-lstatic=owned"] if trace else []),"-o",lib,cwd=RUST)
    return [f"-Ldependency={OUT}",f"--extern=text_k={lib}"]

def compiler():
    binary=Path(shutil.which(LASER)).resolve()
    commit=os.environ["K_PIN"]
    return dict(compiler_pin=commit,laser_sha256=sha256(binary.read_bytes()).hexdigest())

def snapshot():
    root=Path(os.environ.get("BASE_SNAPSHOTS",HERE.parents[2]/"base/snapshot"))
    latest=max(p for p in root.iterdir() if p.name.isdigit() and p.is_dir())
    files={}
    for path in sorted(Path("vendor/base").rglob("*.lsrk")):
        ref=latest/path.relative_to("vendor/base")
        assert path.read_bytes()==ref.read_bytes(), (path,ref)
        print(path,"matches snapshot",latest.name)
        files[str(path)]=dict(snapshot=latest.name,sha256=sha256(path.read_bytes()).hexdigest())
    assert files
    return files

def debug_table():
    run("rustc","--edition=2024","-O",HERE/"oracle/debug.rs","-o",OUT/"visibility",cwd=RUST)
    generated=run(OUT/"visibility")
    assert generated=="".join(Path("debug.lsrk").read_text().splitlines(True)[:2])
    return sha256(generated.encode()).hexdigest()

def generated():
    run("rustc",*rust(),*binding(),HERE/"oracle/generated.rs","-o",OUT/"generated",cwd=RUST)
    results=json.loads(run(OUT/"generated"))
    print("Generated comparison",results,flush=True)
    return results

def main():
    e["base"]=snapshot()
    if "build" not in sys.argv:
        e.update(compiler(),exact3_pin=os.environ.get("EXACT3_PIN"),rustc=run("rustc","--version",cwd=RUST).strip())
    source=bridge()
    path=OUT/"text.lsrk"
    path.write_text(source)
    e["module_sha256"]={name:sha256((OUT/name).read_bytes()).hexdigest() for name in ("exchange.lsrk","postings.lsrk")}
    e["joined_sha256"]=sha256(source.encode()).hexdigest()
    e["rung1"]=dict(commands=["laser verify text.lsrk --target={native64,wasm32} --lean --json",
        "laser build text.lsrk --release --lean --target=native64 --emit-abi . --static-lib libtext.a",
        "laser build text.lsrk --release --lean --target=wasm32 -o text.wasm"])
    for target,flags in [("native64",["--emit-abi",OUT,"--static-lib",OUT/"libtext.a"]),("wasm32",["-o",OUT/"text.wasm"])]:
        obj=json.loads(run(LASER,"verify",path,"--target="+target,"--lean","--json"))
        assert obj["ok"] and obj["lean_certify_ok"]
        a,n=obj["lean_approved_sites"],obj["lean_total_sites"]
        e["rung1"][target]=dict(approved=a,total=n,residual=n-a)
        run(LASER,"build",path,"--release","--lean","--target="+target,*flags)
    import owner
    e["rung1"]["commands"].append("laser build owned.lsrk --owner LaTextStorage --release --lean --emit-abi . --static-lib libowned.a")
    e["rung1"]["owner_sha256"]=owner.build()
    if "build" in sys.argv: return
    if "bench" in sys.argv:
        flags=binding()
        run("rustc",*rust(),*flags,HERE/"oracle/bench.rs","-o",OUT/"bench",cwd=RUST)
        print(run(OUT/"bench"),end="")
        return
    e["debug_table_sha256"]=debug_table()
    data=vectors()
    assert data==Path("oracle/vectors.jsonl").read_text()
    suite=replay(data)+Path("oracle/delivery_tests.lsrk").read_text()
    e["rung2"]=dict(commands=["rustc -O oracle/debug.rs and compare the generated visibility transitions","CARGO_PROFILE_RELEASE_LTO=false cargo build --offline --locked --release -p exact-layout",
        "rustc -Copt-level=3 --extern exact_layout=<rlib> oracle/check.rs -o make && ./make",
        "laser test replay.lsrk --json","laser test mutation.lsrk"],
        cases=len(data.splitlines()),test=test(source+suite))
    e["rung2"]["commands"].append("laser test replay.lsrk --json (retained line table and paragraph)")
    e["rung2"]["owner"]=test(owner.tests())
    e["rung2"]["commands"].append("laser test replay.lsrk --json (shared shape dispatch, collector and posting lifetime)")
    e["rung2"]["dispatch"]=dispatch_test()
    e["rung2"]["commands"].append("oracle/owner.py replays owner mutations on Wasm")
    e["rung2"]["owner_witnesses_rejected"]=owner.witnesses()
    e["rung2"]["generated"]=generated()
    e["rung2"]["commands"].append("rustc -Copt-level=3 oracle/generated.rs with stock exact_layout and text_k")
    from seeds import mutate
    seeds=mutate(source,suite,LASER,OUT,{})
    e["rung2"]["mutations"]=seeds
    e["rung2"]["mutations_rejected"]=len(seeds)
    from witness import witness
    e["rung2"]["commands"].append("oracle/witness.py replays the kmutate survivors on Wasm")
    e["rung2"]["witnesses_rejected"]=witness()
    count=int(run("node","oracle/wasm.mjs",OUT/"text.wasm"))
    assert count==len(data.splitlines())
    e["rung2"]["commands"].append("node oracle/wasm.mjs text.wasm")
    e["rung2"]["wasm_vectors"]=count
    e["rung2"]["vectors_sha256"]=sha256(data.encode()).hexdigest()
    e["rung2"]["line_vectors"]=data.count('{"data"')
    from sweeps import verify
    e["rung2"]["sweep_records"]=verify()
    e["rung2"]["commands"].append("oracle/sweeps.py checks kmutate reports and input hashes")
    joined=join()
    for group in ("lengths","lists","tree","graph"):
        directory=API/group
        for path in (directory/"SOURCES").read_text().split():
            code=(directory/path).read_text()
            if path.startswith("vendor/") and code==Path("vendor/base/text.lsrk").read_text():
                continue
            joined+=code+"\n"
    e["rung2"]["graph"]=test(joined+Path("oracle/graph.lsrk").read_text())
    e["rung2"]["commands"].append("laser test replay.lsrk --json (text with lengths, lists, tree and graph)")
    from adapter.integrate import integrated
    e["rung3"]={
        "commands":["rustc --edition=2024 --crate-type=rlib --crate-name=text_k -Copt-level=3 traced.rs -Lnative=. -lstatic=text -lstatic=owned -o libtext_k.rlib",
                    "oracle/adapter/integrate.py runs each listed suite in the stock workspace and in the scratch overlay with --extern=text_k",
                    "rustc --test oracle/refusals.rs against stock and overlay debug libraries",
                    "oracle/wide.rs compares both libraries to the stock full-width fixtures",
                    "oracle/dispatch.rs compares stock and overlay with successful ABI returns traced and perturbed per entry",
                    "oracle/runtime_metrics.rs compares traced stock and overlay metric bits on runtime inputs",
                    "oracle/large.rs compares stock and overlay on UTF-8 windows and 430 MB Debug",
                    "relink oracle/check.rs against the release overlay and compare all public vectors"],
        "suites":integrated(),
        "scope":"K line and shaping bodies at runtime. Stock graph, external trait dispatch and Rust API representations remain in the overlay."}
    assert compiler().items() <= e.items()
    e["passed"]=True

if __name__=="__main__":
    try: main()
    finally:
        if len(sys.argv)==1:
            report=json.dumps(e,indent=2)+"\n"
            (OUT/"evidence.json").write_text(report)
            # The lead removes the report in its disposable group before
            # running. Never replace an existing checkout snapshot.
            if not Path("evidence.json").exists():
                Path("evidence.json").write_text(report)
