from pathlib import Path
import hashlib, json, os, platform, re, shutil, subprocess, sys, tempfile

root = Path.cwd()
work = Path(os.environ["TMPDIR"]).parent
tree = Path(os.environ["RUST_TREE"]).resolve()
laser = os.environ["LASER"]
if len(sys.argv)==1: sys.argv.append("check")
mode=sys.argv[1]
native = os.environ.copy()
if sys.platform == "darwin":
    sdk = native.get("AT_SDKROOT")
    if not sdk:
        sdk = next((str(p) for p in Path("/Library/Developer/CommandLineTools/SDKs").glob("MacOSX26*.sdk")),None)
    if sdk:
        native["SDKROOT"] = sdk

def run(args, cwd=None, env=None):
    p = subprocess.run(args, cwd=cwd or work, env=env, text=True, stdout=subprocess.PIPE,
                       stderr=subprocess.STDOUT,timeout=5 if mode=="mutant" and args[0]=="node" else None)
    if p.returncode:
        raise RuntimeError(str(args[:3])+"\n"+p.stdout[-3500:])
    return p.stdout

cargo = ["cargo","build","--offline","--locked","--lib","-p","exact-apple-tool","--message-format=json"]
def rust(optimized=False):
    with (work/"cargo.jsonl").open("w") as fp:
        subprocess.run(cargo+(["--config","profile.dev.package.exact-apple-tool.opt-level=3"] if optimized else []),cwd=tree,stdout=fp,check=True)
    libs = [Path(f) for line in (work/"cargo.jsonl").read_text().splitlines()
            for f in json.loads(line).get("filenames",[]) if f.endswith((".rlib",".dylib",".so"))]
    flags = ["-Ldependency="+str(p) for p in sorted({f.parent for f in libs})]
    for name in ["exact_apple_tool","serde_json"]:
        matches=sorted(set(f for f in libs if f.name.startswith("lib"+name) and f.suffix==".rlib"))
        if name=="serde_json":
            (work/"probe.rs").write_text("fn main(){let _:serde_json::Value=exact_apple_tool::launch::distribution(&[0.;10]);}")
            matches=[m for m in matches if subprocess.run(["rustc","--emit=metadata","probe.rs",*flags,"--extern",name+"="+str(m)],cwd=work,capture_output=True).returncode==0]
        lib,=matches
        flags.extend(["--extern",name+"="+str(lib)])
    if not optimized:
        for name in ["serde","toml"]:
            lib=next(f for f in reversed(libs) if f.name.startswith("lib"+name+"-") and f.suffix==".rlib")
            flags.extend(["--extern",name+"="+str(lib)])
    return flags

def harvest():
    flags = rust()
    src=tree/"apple/tool"
    out=work/"apple/tool/src"
    out.mkdir(parents=True,exist_ok=True)
    for f in ["applier_scope.rs","ledger.toml","ratchets.toml"]: shutil.copy(tree/"apple"/f,work/"apple")
    (out/"ratchets.rs").write_text((src/"src/ratchets.rs").read_text()+'\n#[path="rows.rs"] mod sample;\n'+Path("oracle/ratchets.rs").read_text())
    (out/"rows.rs").write_text((src/"src/ratchets/recording.rs").read_text()+'\n'+Path("oracle/rows.rs").read_text())
    recording=(src/"src/ratchets/recording.rs").read_text()
    render=recording[recording.index("let mut row ="):recording.index("    let file =")]
    with (out/"rows.rs").open("a") as f:
        f.write("fn render(app:&str,live:&Ledger,product:(u64,u64))->String{"+render.replace("product.executable_bytes","product.0").replace("product.bundle_bytes","product.1")+"row}\n")
    launch=(src/"src/launch.rs").read_text()
    def section(start,end):
        return launch[launch.index(start):launch.index(end,launch.index(start))]
    (work/"private_launch.rs").write_text(section("const CUT:","/// The two products")+section("fn mark_in(","/// The phone a person")+section("fn is_identifier(","/// The phone's identifier")+section("fn is_bundle_identifier(","/// The phone's two commands"))
    with (work/"private_launch.rs").open("a") as f:
        f.write(section("const FAILED:","/// The refusal of a console"))
        f.write("use exact_apple_tool::launch::{Arm,REFUSED};\n")
        f.write("fn request(round:usize,arm:Arm,nonce:&str)->String{"+section("let asked = format!","let mark = launch(")+"asked}\n")
        f.write("fn finish_marks(marks:Vec<Result<Mark>>,ended:Option<bool>,whole:bool)->Result<Mark>{"+section("let seen = marks.len();","\n    }\n}")+"}\n")
    shutil.copy(src/"tests/fixtures/launch-console.txt",work/"console.txt")
    for name in ["reference.rs","phone.rs"]: shutil.copy(Path("oracle")/name,work)
    run(["rustc","--edition=2021","-O","reference.rs",*flags,"-o","reference"])
    return subprocess.run(["./reference"],cwd=work,capture_output=True,text=True,check=True).stdout

from cases import case

def joined():
    releases=sorted(Path("../../../base/snapshot").glob("[0-9]*"))
    for item in Path("vendor/base").rglob("*.lsrk"):
        if releases:
            snapshot=releases[-1]/item.relative_to("vendor/base")
            if snapshot.read_bytes()!=item.read_bytes(): raise RuntimeError(str(item)+" differs from "+str(snapshot))
    if releases: print("base snapshot",releases[-1].name,flush=True)
    for item in Path("vendor/toml").glob("*.lsrk"):
        published=Path("../../../base/toml")/item.name
        if published.exists() and published.read_bytes()!=item.read_bytes(): raise RuntimeError("stale "+str(item))
    for item in Path("vendor/symbols").glob("*.lsrk"):
        sibling=Path("../symbols")/item.name
        if sibling.exists() and sibling.read_bytes()!=item.read_bytes(): raise RuntimeError("stale "+str(item))

    shutil.copy(os.getenv("MEASURE_TYPES","../types.lsrk"),work/"types.lsrk")
    vendors=["vendor/symbols/"+f+".lsrk" for f in ("names","io","ledger","escape","live")]
    lines=[l for p in vendors+Path("order").read_text().splitlines() for l in Path(p).read_text().splitlines()]
    return "\n".join(sorted([l for l in lines if not l.startswith("from ") or l.startswith('from "types.lsrk"')],key=lambda l:not l.startswith("from ")))+"\n"
def identity():
    version=run([laser,"--version"]).strip()
    return dict(host=platform.platform(),rustc=run(["rustc","--version"]).strip(),
                compiler_pin=re.search("git=([a-f0-9]+)",version)[1],exact3_pin=os.environ["EXACT3_PIN"])

def main():
    global work
    if mode=="mutant":
        work = Path(tempfile.mkdtemp(dir=work))
    if mode not in ("check","bench","harvest","integrate","replay","mutant","mutate","build"):
        raise ValueError("unsupported check mode "+mode)
    initial=run([laser,"--version"]).strip()
    source=joined()
    (work/"measure.lsrk").write_text(source)
    args=["build","measure.lsrk","--release","--lean","--static-lib","libmeasure.a","--emit-abi","abi"]
    if mode not in ("mutant","mutate"):
        log=run([laser,*args],env=native)
        print(log[:300],flush=True)
        approved,total=map(int,re.search(r"(?:LEAN |(?=\d+/\d+ CheckIr))(\d+)/(\d+)",log).groups())
        if mode=="build": return
        if mode=="bench":
            from bench import bench
            return bench(run,work,rust(True))
    if mode=="integrate":
        from integrate import integration
        integration(work,tree,identity(),True)
        return
    from probes import probes,probe_sweep
    if mode=="mutate":
        from mutations import sweep
        sweep(work,run([laser,"--version"]).strip())
        probe_sweep(work)
        from presentation import survey
        survey(work,run([laser,'--version']).strip())
        return
    file=Path("oracle/vectors.jsonl")
    if mode in ("check","harvest"):
        actual=harvest()
        if mode=="harvest": file.write_text(actual)
        if file.read_text()!=actual: raise RuntimeError("Rust oracle differs from recorded vectors")
    rows=list(map(json.loads,file.read_text().splitlines()))
    tests="".join(f"\n@export_abi\npub fn test_measure_{i}() -> bool:\n\tfacets no_gc, fuel\n\t"+case(row).replace("\n","\n\t")+"\n" for i,row in enumerate(rows))
    extra=Path("oracle/private.lsrk").read_text()
    from extra import additions,additional
    extra+="".join(additional(name) for name in additions())
    count=len(rows)+extra.count("pub fn test_")
    (work/"suite.lsrk").write_text(source+tests+extra)
    if mode=="mutant":
        try:
            run([laser,"build","suite.lsrk","--release","--lean","--target=wasm32","-o","suite.wasm"])
            run(["node",str(root/"oracle/wasm.js"),str(count)])
        finally:
            shutil.rmtree(work)
        return
    cmd=["test","suite.lsrk","--json"]
    result=json.loads(run([laser,*cmd],env=native))
    assert result["ok"] and result["passed"]==count and len(result["entries"])==1
    assert result["entries"][0]["status"]=="complete" and result["entries"][0]["path"]=="suite.lsrk"
    print("three arms",count,flush=True)
    wasm=["build","suite.lsrk","--release","--lean","--target=wasm32","-o","suite.wasm"]
    run([laser,*wasm])
    print(run(["node",str(root/"oracle/wasm.js"),str(count)]))
    if mode in ("replay","harvest"): return
    version=run([laser,"--version"]).strip()
    from mutations import sweep
    fixture=probes()
    fixture["mutations"]=probe_sweep(work)
    from presentation import presentation
    reports=presentation(work,tree,version)
    from probe_generated import compare
    fixture["generated"]=compare(work,tree,1000000)
    print("generated probes",fixture["generated"],flush=True)
    survey=sweep(work,version)
    from integrate import integration
    from generated import generate
    from audit import audit
    flags=rust()
    generated=generate(work,tree,flags,1000000)
    if (work/"launch-fixed.jsonl").read_bytes()!=Path("oracle/launch-fixed.jsonl").read_bytes():
        raise RuntimeError("launch reference changed")
    bypass=audit(work,tree,flags)
    report=integration(work,tree,identity(),False)
    if run([laser,"--version"]).strip()!=initial: raise RuntimeError("compiler changed during comparison")
    faults=[r for job in survey.values() for r in job["rows"]]
    data=dict(**identity(),source_sha256=hashlib.sha256(source.encode()).hexdigest(),
              rung3=dict(claimed=False,matched=report["matched"],skip=report["skip"],suites=report["overlay"]),
              rung1=dict(presentation=reports,test_helpers=fixture,command="laser "+" ".join(args),approved=approved,residual=total-approved),
              rung2=dict(bypass=bypass,generated=generated,commands=[" ".join(cargo),"rustc -O oracle/reference.rs","laser "+" ".join(cmd),
                                  "laser "+" ".join(wasm),"node oracle/wasm.js"],
                         seeded=len(faults),refused=sum(r["result"]=="refused" for r in faults),
                         equivalent=sum(r["result"]=="SURVIVED" for r in faults),
                         mutation_command="./check.sh mutate",vectors=len(rows),native=result["passed"],wasm=count,private=count-len(rows)))
    Path("evidence.json").write_text(json.dumps(data,indent=2)+"\n")

if __name__=="__main__": main()
