from pathlib import Path
import test_report
from concurrent.futures import ThreadPoolExecutor
import hashlib, json, os, platform, re, subprocess, sys, tempfile
rust=Path(os.environ["RUST_TREE"]).resolve()/"sdui/server"
work=Path(tempfile.mkdtemp())
print("work",work,flush=True)
laser=os.environ["LASER"]
evidence=dict(exact3=os.environ["EXACT3_PIN"],
              compiler=os.environ["K_PIN"],
              host=platform.platform(),commands=[],rung1={},rung2={},rung3={})
from snapshot import verify as verify_snapshot
evidence["base"]=verify_snapshot()
def run(*args,negative=False):
    args=list(map(str,args))
    cmd=" ".join(args).replace(str(work),"$WORK").replace(str(rust.parents[1]),"$RUST_TREE").replace(os.environ["CARGO_TARGET_DIR"],"$CARGO_TARGET_DIR").replace(laser,"$LASER")
    evidence["commands"].append(cmd)
    p=subprocess.run(args,text=True,capture_output=True)
    if p.returncode!=int(negative):
        print(cmd,p.stdout[:1500:],p.stderr[-2000:])
        raise RuntimeError("unexpected exit "+str(p.returncode))
    return p.stdout

def compiler_version():
    version=run(laser,"--version").strip()
    assert "git="+os.environ["K_PIN"] in version,version
    return version
evidence["laser"]=compiler_version()

def rustc(name,*extra):
    run("rustc","--edition=2021","-O","-Cpanic=abort",f"oracle/{name}.rs",*deps,*extra,"-o",work/name)
    return run(work/name)

url=re.findall(r'validate_first_party_url\((".*?", (?:false|true))\)',(rust/"tests/first_party.rs").read_text())
(work/"url.rs").write_text("vec!["+','.join('('+s+')' for s in url)+"]")
os.environ["URL_CASES"]=str(work/"url.rs")
doc=(rust/"tests/math_and_diagram.rs").read_text()
def section(a,b): return doc[doc.index(a):doc.index(b,doc.index(a))]
(work/"diagram.rs").write_text("{"+section("let specs =", "for spec in &specs")+section("let too_many_nodes =","assert!(layout_diagram(&too_many_nodes)")+section("let too_many_edges =","assert!(layout_diagram(&too_many_edges)")+"let mut v=specs.to_vec();v.extend([too_many_nodes,too_many_edges]);v}")
os.environ["DIAGRAM_CASES"]=str(work/"diagram.rs")
(work/"measure.rs").write_text(section("struct ProportionalMeasurer","fn assert_no_glyph_overlap"))
bad=section("let mut deep", "fn diagrams_flowchart")
literals=re.findall(r'assert!\(parse_tex_to_math_ast\((r?".*?")\)',bad)
assert len(literals)==5
(work/"math.rs").write_text("{"+section("let equations =", "let measurer =")+section("let mut deep","assert!(parse_tex_to_math_ast(&deep)")+section("let huge =", "assert!(parse_tex_to_math_ast(&huge)")+"(equations,vec![deep,huge,"+','.join(s+".to_string()" for s in literals)+"])}")
os.environ.update(MATH_CASES=str(work/"math.rs"),MATH_MEASURER=str(work/"measure.rs"))
party=(rust/"tests/first_party.rs").read_text().split("fn seeded_missed_delta_action_response")[1]
(work/"session.rs").write_text("{"+party[party.index("let digest"):party.index("let skel_id")]+"compiled}")
os.environ["SESSION_CASE"]=str(work/"session.rs")
first=(rust/"tests/first_party.rs").read_text()
probe=first[first.index('let mut tmpl = ScreenTemplate::new("esc"'):]
(work/"manifest.rs").write_text(first[first.index("fn sample_manifest"):first.index("#[test]")]+
    "fn escaping()->(EnvelopeManifest,exact_sdui_server::CompiledScreen){"+
    probe[:probe.index("let rust_consts")]+probe[probe.index("let manifest ="):probe.index("let ts =")]+"(manifest,compiled)}")
os.environ["MANIFEST"]=str(work/"manifest.rs")
example=(rust/"examples/sdui_demo_server.rs").read_text()
def extract(a,b):
    start=example.index(a)
    return example[start:example.index(b,start)]
(work/"example.rs").write_text(extract("fn parse_query(","fn read_request(")+extract("fn request_host_name(","fn handle_app_client(")+"fn site_file(path:&str)->&str {"+extract("let rel = match path","if let Some(bytes) = ctx.site_files")+"rel}\n")
os.environ["EXAMPLE"]=str(work/"example.rs")
evidence["rustc"]=run("rustc","--version").strip()
agent=(rust/"tests/agent_eval.rs").read_text()
fixtures=re.findall(r'r##"(?:theme\n|component )[\s\S]*?"##',agent)
assert len(fixtures)==6,len(fixtures)
(work/"contract.rs").write_text("["+ ",".join(fixtures)+"]")
os.environ.update(CONTRACT_CASES=str(work/"contract.rs"),ORACLE_WORK=str(work))
metadata=json.loads(run("cargo","metadata","--manifest-path",rust/"Cargo.toml","--offline","--locked","--no-deps","--format-version","1"))
downstream=sorted(p["name"] for p in metadata["packages"]
                  if any(d["name"]=="exact-sdui-server" for d in p["dependencies"]))
evidence["rung3"].update(dependents=len(downstream),dependent_packages=downstream,tested_dependents=[])
artifacts=run("cargo","build","--manifest-path",rust/"Cargo.toml","--offline","--locked","--release","-p","contract","-p","exact-sdui-server","--lib","--message-format=json")
deps=[]
for item in map(json.loads,artifacts.splitlines()):
    for path in item.get("filenames",[]):
        if path.endswith((".rlib",".so",".dylib")):
            flag="-Ldependency="+str(Path(path).parent)
            if flag not in deps: deps.append(flag)
            if path.endswith(".rlib") and item["target"]["name"] in ["exact_sdui_server","exact_sdui_wire","serde_json","exact_vector","exact_engine_wire","contract","exact_plan"]:
                if any(x.startswith(item["target"]["name"]+"=") for x in deps): continue
                deps+=["--extern",item["target"]["name"]+"="+path]
os.environ.update(WIDGETS=str(rust/"tests/widgets.rs"),CTX=str(work/"ctx.lsrk"))
src=work/"server.lsrk"
modules=Path("order").read_text().split()
def join():
    return "\n".join(re.sub(r"^from .* import .*\n", "", Path(m+".lsrk").read_text(), flags=re.M) for m in modules)
src.write_text(join())
from audit import audit
evidence["audit"]=audit(src.read_text())
from audit import exports
from http_checks import support
evidence["exports"]=exports(rust,src.read_text(),support())
abi=work/"abi"
run(laser,"build",src,"--release","--lean","--emit-abi",abi,"--static-lib",abi/"libss.a")
if "bench" in sys.argv:
    os.environ["BINDINGS"]=str(abi/"server.rs")
    samples=rustc("bench","-Lnative="+str(abi),"-lstatic=ss")
    print(samples,end="")
    Path("oracle/bench.csv").write_text(samples)
    rss={}
    for arm in ["k","rust"]:
        rss[arm]=int(run("python3","-c",
            "import resource,subprocess,sys;subprocess.run(sys.argv[1:],stdout=subprocess.DEVNULL,check=True);"
            "print(resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss//(1024 if sys.platform=='darwin' else 1))",
            work/"bench",arm))
    print("process peak KiB",rss)
    Path("oracle/memory.json").write_text(json.dumps(rss)+"\n")
    sys.exit()
os.environ["BINDINGS"]=str(abi/"server.rs")
evidence["whitespace_scalars"]=int(rustc("unicode","-Lnative="+str(abi),"-lstatic=ss"))
run("rustc","--edition=2021","-O","oracle/debug_ranges.rs","-o",work/"debug_ranges")
assert run(work/"debug_ranges") in src.read_text()
assert evidence["whitespace_scalars"]==1112064
libm=run("cargo","build","--manifest-path",rust/"Cargo.toml","--offline","--locked","--release","-p","libm","--lib","--message-format=json")
math_lib=next(p for item in map(json.loads,libm.splitlines()) if item.get("package_id","").endswith("libm@0.2.16") for p in item.get("filenames",[]) if p.endswith(".rlib"))
run("rustc","--edition=2021","-O","-Cpanic=abort","oracle/platform.rs","--extern","libm="+math_lib,"-o",work/"platform")
evidence["platform_math"]=json.loads(run(work/"platform",work/"angles"))
angles=(work/"angles").read_text()
assert angles==Path("oracle/angles.txt").read_text()
saved=Path("oracle/vectors.txt")
def reference():
    harvested=rustc("vectors")
    data=(work/"ctx.lsrk").read_text()+harvested
    if "record" in sys.argv: saved.write_text(data)
    assert saved.read_text()==data, "reference drift"
    print("reference matched",flush=True)
if "record" in sys.argv: reference()
vectors=saved.read_text()+angles+Path("oracle/guards.txt").read_text()
tests=vectors.count("pub fn test_ss_")
core=src.read_text()
helpers=Path("oracle/replay.lsrk").read_text()
evidence["k_source_sha256"]=hashlib.sha256(src.read_bytes()).hexdigest()
r=evidence["rung2"]
r.update(vectors=tests,vectors_sha256=hashlib.sha256(vectors.encode()).hexdigest(),mutations=[])
replay=work/"replay.lsrk"
replay.write_text(core+"\n"+helpers+"\n"+vectors)
def verify(target):
    v=json.loads(run(laser,"verify",src,"--lean","--target="+target,"--json"))
    assert v["ok"] and v["lean_certify_ok"]
    a=v["lean_approved_sites"]
    result=dict(approved=a,residual=v["lean_total_sites"]-a)
    print(target,result,flush=True)
    return result
def positive():
    v=test_report.report(replay,run(laser,"test",replay,*test_report.args),False)
    assert v["ok"] and v["passed"]==core.count("fn test_")+tests,v
    assert set(v["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    print(v["passed"],v["arms"],flush=True)
    return v
def wasm():
    run(laser,"build",replay,"--release","--lean","--target=wasm32","--wasm-ld-arg","-zstack-size=2097152","-o",work/"tests.wasm")
    n=int(run("node","oracle/wasm.js",work/"tests.wasm").split()[-1])
    assert n==tests,n
    print("wasm",n,flush=True)
    return n

from mutate import mutations
from focused import prune
table=[line.split("\t") for line in Path("oracle/mutations.tsv").read_text().splitlines()]
base=core+"\n"+vectors[:vectors.index("pub fn test_ss_")]+helpers+"\n"
def negative(i):
    batch=table[i:i+20]
    mutant=work/f"mutant{i}.lsrk"
    raw=base+mutations(base+vectors,batch)
    mutant.write_text(prune(raw,None))
    result=test_report.report(mutant,run(laser,"test",mutant,*test_report.args,negative=True),True)
    assert result["failed"]==len(batch) and result["passed"]==core.count("fn test_"),(i,result)
    print("rejected",i+1,"through",i+len(batch),flush=True)
    return batch

# The differential and mutation jobs can read the committed vectors in
# parallel. Reharvest from Rust and require equality before publication.
with ThreadPoolExecutor(max_workers=2) as pool:
    ref=None if "record" in sys.argv else pool.submit(reference)
    web=pool.submit(wasm)
    pos=pool.submit(positive)
    verifies={t:pool.submit(verify,t) for t in ("native64","wasm32")}
    batches=[] if "smoke" in sys.argv else [pool.submit(negative,i) for i in range(0,len(table),20)]
    if ref: ref.result()
    evidence["rung1"]={t:job.result() for t,job in verifies.items()}
    v=pos.result()
    r.update(passed=v["passed"],arms=v["arms"],wasm=web.result())
    for job in batches: r["mutations"].extend(job.result())
if "smoke" in sys.argv: sys.exit()
assert helpers==Path("oracle/replay.lsrk").read_text()
assert vectors==saved.read_text()+angles+Path("oracle/guards.txt").read_text()
assert src.read_text()==join(), "implementation changed mid-run"
logs=run("python3","-B","oracle/adapter/run.py",abi)
evidence["transport"]=json.loads(Path("oracle/transport.json").read_text())
passed=[int(x) for x in re.findall(r"test result: ok. (\d+) passed",logs)]
assert sum(passed)>0,logs
evidence["rung3"].update(calls=json.loads((abi/"calls.json").read_text()),server_tests=sum(passed),per_target=passed,adapter="partial",command="cargo test --offline --locked -p exact-sdui-server --no-fail-fast")
print("server integration",sum(passed),flush=True)
calls=evidence["rung3"]["calls"]
files={}
for path in sorted((rust/"tests").glob("*.rs")):
    names=re.findall(r"#\[test\]\s+fn (\w+)",path.read_text())
    files[path.name]={"cases":len(names),"observed":sum(name in calls for name in names)}
assert sum(v["cases"] for v in files.values())==sum(passed)
evidence["rung3"]["by_file"]=files
for row in __import__("csv").DictReader(Path("coverage.csv").read_text().splitlines()):
    if row["status"]=="replayed":
        f=files[Path(row["rust_path"]).name]
        assert f["observed"]==f["cases"]>0,row
evidence["rung3"]["bypass"]=json.loads((abi/"bypass.json").read_text())
evidence["generated"]=json.loads(rustc("grammar","--extern","ss_bindings="+str(abi/"libss_bindings.rlib"),"-Lnative="+str(abi),"-Lnative="+str(abi/"http")))
assert evidence["generated"]["cases_per_entry"]>=1_000_000
entries=(abi/"entries.txt").read_text().splitlines()
refused=[]
for entry in entries:
    cmd=[work/"grammar",entry]
    evidence["commands"].append("$WORK/grammar "+entry)
    fault=subprocess.run(cmd,text=True,capture_output=True)
    assert fault.returncode==41 and fault.stderr.strip()=="discarded native result for "+entry,(entry,fault)
    refused.append(entry)
evidence["generated"]["adapter_controls"]=dict(entries=len(entries),refused=len(refused),functions=refused)
print("refused Rust answers after native call",len(refused),"/",len(entries),flush=True)
evidence["scaling_sha256"]=hashlib.sha256(Path("oracle/scaling.csv").read_bytes()).hexdigest()
print("generated", len(evidence["generated"]["entries"]), "entries",evidence["generated"]["cases_per_entry"],flush=True)
assert compiler_version()==evidence["laser"], "compiler changed during check"
Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
