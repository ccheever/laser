"""Regenerate the reference in scratch. A replay or build needs no Rust tree."""
import functools, hashlib, json, os, platform, re, shutil, subprocess, sys
from pathlib import Path

here = Path.cwd()
work = Path(os.environ["TMPDIR"]).resolve()
rust = Path(os.environ.get("RUST_TREE", ".")).resolve()
tests = rust/"apple/tool/tests"
laser = os.environ["LASER"]
# Laser uses its own linker. Prefer a CLT SDK without the extended
# arm64e target spelling if the current SDK is newer than that linker.
def native_environment():
    env=os.environ.copy()
    if env.get("AT_SDKROOT"):
        env["SDKROOT"]=env["AT_SDKROOT"]
    elif sys.platform=="darwin" and shutil.which("pkgutil"):
        import plistlib
        if env.get("SDKROOT"):
            current=Path(env["SDKROOT"])/"usr/lib/libSystem.tbd"
            if current.is_file() and b"arm64e.x" not in current.read_bytes(): return env
        package="com.apple.pkg.CLTools_Executables"
        info=subprocess.run(["pkgutil","--pkg-info-plist",package],capture_output=True)
        if info.returncode==0:
            location=Path(plistlib.loads(info.stdout)["install-location"])
            items=subprocess.run(["pkgutil","--files",package],capture_output=True,text=True)
            for entry in items.stdout.splitlines():
                if Path(entry).name!="CommandLineTools": continue
                sdks=(location/entry/"SDKs").glob("MacOSX*.sdk")
                for sdk in sorted(sdks,reverse=True):
                    stub=sdk/"usr/lib/libSystem.tbd"
                    if stub.is_file() and b"arm64e.x" not in stub.read_bytes():
                        env["SDKROOT"]=str(sdk)
                        return env
    return env

native=native_environment()
results=work/"reports"
results.mkdir(parents=True,exist_ok=True)

def run(args, cwd=work, env=None):
    p = subprocess.run(args, cwd=cwd, capture_output=True, text=True, env=env)
    if p.returncode:
        print(p.stdout[-2000:], p.stderr[-3000:], file=sys.stderr)
        raise SystemExit(p.returncode)
    return p.stdout + (p.stderr if args[0]==laser and "--json" not in args else "")

def build(name, args):
    cmd = [laser,"build",name,"--release","--lean",*args]
    log = run(cmd,env=native)
    print(log[:180],flush=True)
    a,b = map(int,re.search(r"(?:LEAN |(?=\d+/\d+ CheckIr sites approved by Lean))(\d+)/(\d+)",log).groups())
    return dict(command="laser "+" ".join(cmd[1:]),approved=a,residual=b-a)

def join():
    return "\n".join(Path(p).read_text() for p in Path("order").read_text().splitlines())

def harness():
    s = (tests/"fields/completed.rs").read_text()
    frag = s[s.index("fn work("):s.index("fn exposes_text(")]
    assert frag.count("within_take_budget(&[")==1
    (work/"budget.inc").write_text(frag.replace("#[test]","").replace("within_take_budget(&[","observe(&["))
    rows = ""
    for setting in ("yes","no"):
        args = ["rustc","--edition=2021","budget.rs","-o","budget","-C","overflow-checks="+setting]
        if setting=="yes": args += ["--cfg","overflow_checks_on"]
        shutil.copyfile("oracle/budget.rs",work/"budget.rs")
        run(args+libs(("serde_json","exact_apple_tool")))
        rows += run([work/"budget"])
    x=(tests/"fields/xctest.rs").read_text()
    x=x[x.index("pub(super) fn"):].replace("use exact_apple_tool::{run, strings};","use exact_apple_tool::strings;")
    (work/"xctest.inc").write_text(x)
    shutil.copyfile(tests/"fields/Burst.swift",work/"Burst.swift")
    shutil.copyfile("oracle/xctest.rs",work/"xctest.rs")
    run(["rustc","--edition=2021","xctest.rs","-o","xctest",*libs(("serde_json","exact_apple_tool"))])
    rows += run([work/"xctest"])
    from harvest import simulator,launch,plans,probes,walks,diagnostics
    return rows+simulator(work,rust,run,libs)+launch(work,rust,run,libs)+plans(work,rust,run,libs)+probes(work,rust,run,libs)+walks(work,rust,run,libs)+diagnostics(work,rust,run,libs)

@functools.lru_cache(None)
def libs(names):
    manifest = work/"cargo.jsonl"
    cmd=["cargo","test","--offline","--locked","-p","exact-apple-tool","--test","fields","--no-run","--message-format=json"]
    manifest.write_text(run(cmd,cwd=rust))
    paths={}
    folders=set()
    for row in map(json.loads,manifest.read_text().splitlines()):
        if row["reason"]=="compiler-artifact":
            for p in row["filenames"]:
                folders.add(str(Path(p).parent))
                if p.endswith(".rlib"): paths[row["target"]["name"]]=p
    return [x for folder in sorted(folders) for x in ("-L","dependency="+folder)] + [x for n in names for x in ("--extern",n+"="+paths[n])]

def case(row):
    if row[0]=="xctest":
        from cases import xctest
        return xctest(row)
    _, values, turns, checked, expected = row
    lines=[f"var data: FixedArray[u64,{max(1,len(values))}]=fixed_new()"]
    lines.extend(f"data[{i}]={v}" for i,v in enumerate(values))
    lines.append(f"return at_fields_budget(rows: data.as_slice().take({len(values)}), turns: {turns}, checked: {str(checked).lower()})=={expected}")
    return "\n".join(lines)

def replay(rows):
    from cases import simulator_cases,plan_cases,probe_cases,walk_cases,diagnostic_cases
    cases = [case(r) for r in rows if r[0] in ("budget","xctest")] + simulator_cases(rows)+plan_cases(rows)+probe_cases(rows)+walk_cases(rows)+diagnostic_cases(rows)
    cases.append("var data: FixedArray[u64,1]=fixed_new()\nreturn at_fields_budget(rows: data.as_slice(), turns: 0, checked: true)==2")
    cancel=""
    if any(r[:2]==["sample","pairs"] for r in rows):
        cancel="\nfn at_fields_cancel_visit(first, second: u32, edit log: Slice[u64]) -> bool:\n\treturn false\n"
    return Path("oracle/notes_bounds.lsrk").read_text()+Path("oracle/xctest_bounds.lsrk").read_text()+"".join(f"\npub fn test_at_fields_{i}() -> bool:\n\tfacets fuel\n\t"+c.replace("\n","\n\t")+"\n" for i,c in enumerate(cases))+cancel

def verify(source, cases):
    count=cases.count("pub fn test_at_fields_")
    (work/"suite.lsrk").write_text(source+cases)
    cmd=[laser,"test","suite.lsrk","--json","--pilot-fuel","200000000","--native-timeout-ms","3600000"]
    report=json.loads(run(cmd,env=native))
    assert report["ok"] and report["passed"]==count and not report["failed"]
    assert report["arms"]==["native-o3","native-asan-ubsan","pilot"]
    assert [(x["path"],x["status"]) for x in report["entries"]]==[("suite.lsrk","complete")]
    print(count,"three-arm checks passed",flush=True)
    (work/"portable.lsrk").write_text(source+cases.replace("pub fn test_","@export_abi\npub fn test_"))
    wasm=build("portable.lsrk",["--target=wasm32","-o","fields.wasm"])
    wasm["passed"]=int(run(["node",here/"oracle/wasm.js",str(count)]))
    return dict(command="laser "+" ".join(cmd[1:]),arms=report["arms"],passed=count,wasm=wasm)

def generated():
    for name in ("generated.rs","readers.rs"):
        shutil.copyfile(Path("oracle")/name,work/name)
    fields=(tests/"fields.rs").read_text()
    q=fields[fields.index("    let guard = concat!("):]
    q=q[:q.index("\n    assert!(")]
    guard=q.split("let guard = ")[1].split(";\n    let helper")[0]
    helper=q.split("let helper = ")[1].split(";\n    let follows_take")[0]
    take="concat!("+q.split("source.contains(concat!(")[1].split("\n            ))")[0]+")"
    body="concat!("+q.split("body.starts_with(concat!(")[1].split("\n                ))")[0]+")"
    helpers=(tests/"simulator/qualification.rs").read_text()
    script="const SCRIPT:"+Path("oracle/probes.rs").read_text().split("const SCRIPT:")[1]
    (work/"reader-oracles.inc").write_text(
        helpers[helpers.index("fn diagnostic("):helpers.index("pub(crate) fn qualify(")]
        +script+f"const GUARD:&str={guard}; const HELPER:&str={helper}; const TAKE:&str={take}; const BODY:&str={body};\n"
        +"fn queue(source:&str,field:&str)->bool {\n"+q+"\n follows_take(source,field)\n}\n")
    cmd=["rustc","--edition=2021","-Awarnings","-O","generated.rs","-L","native=.","-l","static=fields","-o","generated"]
    records=[r for r in Path("oracle/vectors.jsonl").read_text().splitlines() if json.loads(r)[0]=="budget"]
    (work/"budgets.jsonl").write_text("\n".join(records)+"\n")
    run(cmd+libs(("serde_json",)))
    counts,tested,panics=json.loads(run([work/"generated"]))
    assert tested==len(records) and panics==sum(json.loads(r)[-1]==3 for r in records)
    results={name:dict(accepted=a,refused=b) for name,a,b in zip(
        ("xctest","swift","symbols","link_map","traits","identity","checkpoint","notes",
         "qualification","product_text","keyboard","queue"),counts[::2],counts[1::2])}
    assert len(results)==12 and all(sum(r.values())==1_000_000 for r in results.values())
    return dict(command="./check.sh generated",seed="519900030a11",results=results,
                budget=dict(tested=tested,panics=panics))

def inventory():
    import csv,collections
    rows=list(csv.DictReader(Path("coverage.csv").read_text().splitlines()))
    assert len(set(r["rust_path"] for r in rows))==len(rows)==9
    by_rung=collections.Counter()
    digest=hashlib.sha256()
    for r in rows:
        path=rust/r["rust_path"]
        data=path.read_bytes()
        digest.update(data)
        assert data.count(b"\n")==int(r["rust_lines"]),path
        assert r["kind"]=="test" and (r["status"],r["rung"]) in [("replayed","2"),("partial","1"),("untouched","0")]
        assert all(Path(p).exists() for p in r["k_paths"].split()),r
        by_rung[r["rung"]]+=1
    # A group may not claim another lane's row, including in the lead table.
    paths={r["rust_path"] for r in rows}
    for other in here.parents[2].rglob("coverage.csv"):
        if other.resolve()==here/"coverage.csv": continue
        with other.open() as table:
            for entry in csv.DictReader(table):
                assert entry.get("rust_path") not in paths,(other,entry)
    return dict(files=len(rows),lines=sum(int(r["rust_lines"]) for r in rows),rungs=dict(by_rung),sha256=digest.hexdigest())

def sdk_run():
    from sdk import compile_probes
    result=compile_probes()
    result["compiler"]=os.environ["K_PIN"]
    result["exact3"]=os.environ["EXACT3_PIN"]
    result["host"]=platform.platform()
    result["sha256"]=hashlib.sha256(Path("oracle/probes.lsrk").read_bytes()+Path("oracle/sdk.py").read_bytes()).hexdigest()
    print(result,flush=True)
    (results/"sdk.json").write_text(json.dumps(result,indent=2)+"\n")
    if result.get("exit",0): raise RuntimeError("SDK probes failed")
    return result

def main(mode):
    import collections
    from providers import providers,fixture
    if mode not in ("build","replay","harvest","bench","audit","integrate","sdk","check","full","generated","bridge"):
        raise SystemExit("expected build, replay, harvest, bench, audit, integrate, sdk, check, full, bridge or generated")
    version=run([laser,"--version"]).strip()
    pin=re.search(r"git=([a-f0-9]{40})",version)[1]
    assert os.environ.setdefault("K_PIN",pin)==pin
    if mode not in ("build","replay","audit"):
        rustc=run(["rustc","--version"]).strip()
        if rustc.split()[1]!="1.100.1": raise RuntimeError("Wrong reference toolchain: "+rustc)
    if mode not in ("build","replay","audit","bench") and not (rust/"apple/tool/Cargo.toml").is_file():
        raise SystemExit("Set RUST_TREE to the pinned Exact3 tree")
    if mode=="audit":
        import audit
        return print(audit.run())
    if mode=="integrate":
        import integration
        return integration.combined()
    source=providers(work)+fixture()+join()
    for name in ("xctest","schema","notes","device","fields","probes","walk","diagnostics"):
        part=Path("oracle",name+".lsrk").read_text()
        source+="\n"+"\n".join(line for line in part.splitlines() if not line.startswith('from "'))+"\n"
    # Export existing slice predicates for the native generated comparison.
    for entry in ("traits","identity","checkpoint","notes_compare","qualify","product_text","keyboard","queue"):
        symbol="fn at_fields_"+entry+"("
        assert source.count(symbol)==1,symbol
        source=source.replace(symbol,"@export_abi\npub "+symbol)
    (work/"fields.lsrk").write_text(source)
    lean=build("fields.lsrk",["--static-lib","libfields.a","--emit-abi","abi"])
    if mode=="build": return
    if mode=="bench":
        from bench import bench
        return bench()
    if mode=="bridge":
        import integration,harvest
        harvest.plans(work,rust,run,libs)
        return print(integration.live_bridge())
    if mode=="sdk": return sdk_run()
    if mode=="generated": return print(generated())
    vectors=Path("oracle/vectors.jsonl")
    if mode!="replay":
        data=harness()
        (results/"vectors.jsonl").write_text(data)
        if mode=="harvest": return print("Wrote",results/"vectors.jsonl")
        assert data==vectors.read_text(), "Rust vectors changed"
    rows=list(map(json.loads,vectors.read_text().splitlines()))
    checks=verify(source,replay(rows))
    if mode=="replay": return
    import audit,integration
    checks["generated"]=generated()
    checks["mutations"]=audit.run()
    checks["sdk"]=sdk_run()
    report=Path("integration.json")
    cached=json.loads(report.read_text()) if report.exists() else {}
    if mode=="full" or cached.get("identity")!=integration.identity():
        result=integration.combined()
        fresh=True
    else:
        result=cached
        integration.validate(result)
        fresh=False
    checks["bridge"]=integration.live_bridge()
    evidence=dict(compiler=pin,laser=version,exact3=os.environ["EXACT3_PIN"],
                  host=platform.platform(),rustc=rustc,inventory=inventory(),
                  sha256=hashlib.sha256(source.encode()).hexdigest(),rung1=lean,
                  rung2=dict(vectors=len(rows),categories=dict(collections.Counter(r[0] for r in rows)),
                             oracle="./check.sh harvest",rust_build="cargo test --offline --locked -p exact-apple-tool --test fields --no-run --message-format=json",
                             vectors_sha256=hashlib.sha256(vectors.read_bytes()).hexdigest(),**checks),
                  rung3=dict(passed=False,fresh_cargo_suites=fresh,reason="Only selected providers linked. See integration.json for exclusions and failures.",
                             evidence=result))
    (results/"evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
    print("Evidence:",results/"evidence.json",flush=True)
    print("Verified",len(rows),"Rust vectors and",checks["mutations"]["refused"],"refused mutations",flush=True)
if __name__=="__main__": main(sys.argv[1] if len(sys.argv)>1 else "check")
