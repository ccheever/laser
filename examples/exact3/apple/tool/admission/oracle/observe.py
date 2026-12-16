"""Differential checks of the host-independent portions of the scene tests."""
import platform,os,sys,hashlib,json,re
from pathlib import Path
if os.environ.get("KMUTATE_ROOT"):
    os.environ["AT_WORK"]=os.environ["KMUTATE_ROOT"]
from check import work,run,evidence,laser,lit,root
obs=Path("oracle/observations")
names=["cases","safe_area","colour"]

def reference(name):
    folder=Path(os.environ["RUST_TREE"])/"apple/tool/tests/scene_admission"
    src=(folder/(name+".rs")).read_text()
    main=(obs/(name+".rs")).read_text()
    if name=="cases":
        a=src.index("let check_work =")
        main=main.replace("// @original",src[a:src.index("    let symbol =",a)])
    elif name=="safe_area":
        a=src.index("fn check_padding(")
        b=src.index("let marker =",a)
        main=main.replace("// @padding",src[a:src.index("\n}",a)+2])
        main=main.replace("// @original",src[b:src.index("    if points(",b)])
    else:
        for tag,start in [("first","if borders[0]"),("second",'if tree["fixtureAccepted"]')]:
            a=src.index(start)+3
            main=main.replace("/* @"+tag+" */",src[a:src.index(" {",a)])
    assert " @original" not in main and "/* @" not in main
    return '''mod k {include!("abi/observation.rs");}
fn next(seed:&mut u64)->u64 {
    *seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *seed
}
fn limit()->usize {std::env::args().nth(1).unwrap().parse().unwrap()}
'''+main

def serde():
    log,_=run("scene_deps",["cargo","build","--locked","--offline","-p","serde_json",
                            "--message-format=json"],cwd=Path(os.environ["RUST_TREE"]))
    libs=[Path(f) for line in log.splitlines() if line.startswith("{")
          for f in json.loads(line).get("filenames",[]) if f.endswith(".rlib")]
    lib,=[x for x in libs if x.name=="libserde_json.rlib" or x.name.startswith("libserde_json-")]
    return ["--extern","serde_json="+str(lib)]+[arg for path in sorted({x.parent for x in libs})
                                               for arg in ["-L","dependency="+str(path)]]

def approval(log):
    if "CheckIr (no sites)" in log: return 0,0
    return map(int,re.search(r"(?:LEAN )?(\d+)/(\d+)(?= CheckIr|\))",log).groups())

def rust(name,dependencies,count):
    d=work/("scene-"+name)
    d.mkdir(exist_ok=True)
    (d/"observation.lsrk").write_bytes((obs/(name+".lsrk")).read_bytes())
    log,r=run(name+"_archive",[laser,"build","observation.lsrk","--release","--lean",
                 "--static-lib","libobservation.a","--emit-abi","abi"],cwd=d)
    a,b=approval(log)
    r.update(approved=a,residual=b-a)
    code=reference(name)
    (d/"reference.rs").write_text(code)
    run(name+"_reference",["rustc","--edition=2021","-O","reference.rs",*dependencies,
            "-L","native=.","-l","static=observation","-o","reference"],cwd=d)
    log,r=run(name+"_generated",["./reference",str(count)],cwd=d)
    lines=log.splitlines()
    compared=int(lines.pop().removeprefix("compared "))
    assert compared==count and lines
    r.update(compared_per_entry=compared,reference_sha256=hashlib.sha256(code.encode()).hexdigest(),
             fixed=len(lines),entries=re.findall(r"pub fn (\w+)",(d/"observation.lsrk").read_text()))
    return "\n".join(lines)+"\n"

def check_line(name,v):
    flag=lambda x:str(x).lower()
    if name=="cases":
        scroll,values,answer=v
        params=", ".join(f"{k}: {x}" for k,x in zip("attempts publications paints rows reads visits".split(),values))
        return f"if at_admission_scope_work(scroll: {flag(scroll)}, {params})!={flag(answer)}: return false"
    if name=="safe_area":
        padded,bits,answer=v
        arm=platform.machine() in ("arm64","aarch64")
        lines=[f"frame[{i}]={x}" for i,x in enumerate(bits)]
        lines.append(f"if not at_admission_marker(frame: frame.as_slice(), padded: {flag(padded)}, arm: {flag(arm)}, edit dst: dst.as_mut_slice()): return false")
        lines.extend(f"if dst[{i}]!={x}: return false" for i,x in enumerate(answer))
        return "\n\t".join(lines)
    if v[0]=="edge":
        _,a,b,wa,wb,answer=v
        return f"if at_admission_inset(role: {lit(bytes(a))}, literal: {lit(bytes(b))}, role_width: {wa}, literal_width: {wb})!={flag(answer)}: return false"
    _,count,a,b,answer=v
    return f"if at_admission_colour_revisions(count: {count}, first: {lit(a)}, second: {lit(b)})!={flag(answer)}: return false"

def source(name):
    repro=Path("repro",name+".lsrk").read_text()
    if name=="scene_admission":
        simulator=Path("../devices/simulator.lsrk").read_text()
        return simulator[:simulator.index("@export_abi\npub fn at_simctl(")]+"\n"+repro
    src=(obs/(name+".lsrk")).read_text()+"\n"+repro
    vectors=(obs/(name+".jsonl")).read_text().splitlines()
    for i in range(0,len(vectors),12):
        src+=f"\npub fn test_{name}_{i}() -> bool:\n\tfacets fuel\n"
        if name=="safe_area":
            src+="\tvar frame: FixedArray[u64,8]=fixed_new()\n\tvar dst: FixedArray[u64,4]=fixed_new()\n"
        for line in vectors[i:i+12]:
            src+="\t"+check_line(name,json.loads(line))+"\n"
        src+="\treturn true\n"
    return src

def replay(name,mode="both"):
    src=source(name)
    d=work/("scene-"+name)
    d.mkdir(exist_ok=True)
    (d/"fixed.lsrk").write_text(src)
    n=src.count("pub fn test_")
    if mode!="fast":
        log,r=run(name+"_test",[laser,"test","fixed.lsrk","--json","--native-timeout-ms","3600000"],cwd=d)
        report=json.loads(log)
        entry,=report["entries"]
        assert report["ok"] and report["passed"]==n and not report["entry_errors"]
        assert entry["status"]=="complete" and len(entry["tests"])==n and not entry["error"]
        assert report["arms"]==["native-o3","native-asan-ubsan","pilot"]
        r.update(passed=report["passed"],arms=report["arms"])
    if mode!="slow":
        log,r=run(name+"_wasm",[laser,"build","fixed.lsrk","--release","--lean","--target=wasm32","-o","fixed.wasm"],cwd=d)
        a,b=approval(log)
        r.update(approved=a,residual=b-a)
        log,r=run(name+"_wasm_run",["node",root/"oracle/wasm.js","fixed.wasm",str(n)],cwd=d)
        r["passed"]=int(log.split()[0])
        assert r["passed"]==n

def inputs(name):
    return [obs/(name+ext) for ext in (".lsrk",".rs",".jsonl")]+[
        Path("repro",name+".lsrk"),Path("oracle/observe.py"),Path("oracle/wasm.js"),Path("oracle/toolchain.py"),Path("oracle/check.py")]

def verify(chosen,count,record=False):
    deps=serde() if any(name in names for name in chosen) else []
    for name in chosen:
        if name=="scene_admission":
            replay(name)
            continue
        actual=rust(name,deps,count)
        path=obs/(name+".jsonl")
        if record and not path.exists(): path.write_text(actual)
        assert path.read_text()==actual,name
        replay(name)
        print(name,len(actual.splitlines()),"vectors",count,"per entry",flush=True)

if __name__=="__main__":
    if sys.argv[1] in ("fast","slow"):
        replay(sys.argv[2],sys.argv[1])
    else:
        verify(sys.argv[2:],4096 if sys.argv[1]!="full" else 1_000_000,sys.argv[1]=="record")
        (work/"scene-evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
