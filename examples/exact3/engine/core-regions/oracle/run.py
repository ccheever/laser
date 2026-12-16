"""Use a disposable workspace so the pinned Rust reference stays pristine."""
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
import platform
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

# Resolve paths relative to the caller before switching to the crate.
root=Path(__file__).resolve().parent.parent
for name in ("CARGO_TARGET_DIR","LASER_CACHE_DIR","RUST_TREE"):
    if os.environ.get(name):
        os.environ[name]=str(Path(os.environ[name]).resolve())
for name in ("LASER","LASER_LEAN_CHECK"):
    os.environ[name]=str(Path(shutil.which(os.environ[name])).resolve())
os.chdir(root)
target=Path(os.environ["CARGO_TARGET_DIR"])
target.mkdir(exist_ok=True,parents=True)
work=target/"regions"
work.mkdir(exist_ok=True)
os.environ["TMPDIR"]=str(work)
laser=os.environ["LASER"]
abi=work/"abi"
src=work/"regions.lsrk"

def compiler_id():
    commit=os.environ.get("K_PIN") or os.environ["LASER_PIN"]
    assert re.fullmatch("[0-9a-f]{40}",commit)
    return commit,hashlib.sha256(Path(laser).read_bytes()).hexdigest()

def command(args):
    return shlex.join(list(map(str,args))).replace(str(work),"$WORK").replace(str(target),"$CARGO_TARGET_DIR").replace(laser,"$LASER")

compiler, binary = compiler_id()
report = dict(rust_pin=os.environ.get("EXACT3_PIN"), compiler_pin=compiler, compiler_sha256=binary,
              host=platform.platform(), package="exact-core-regions")
section = report["rung2"] = {}

def run(*args, reject=False, cwd=None):
    cmd = command(args)
    if cwd:
        cmd = "cd "+str(cwd).replace(str(copies_dir),"$COPIES")+" && "+cmd
    section.setdefault("commands", []).append(cmd)
    print(cmd, flush=True)
    p = subprocess.run(args, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    (work/"last.log").write_text(p.stdout)
    if "test" in args and "cargo" in args:
        (work/(args[args.index("-p")+1]+".log")).write_text(p.stdout)
    if bool(p.returncode) != reject:
        raise RuntimeError(p.stdout[-3000:])
    return p.stdout

def install(source, target):
    target.parent.mkdir(exist_ok=True, parents=True)
    if not target.exists() or source.read_bytes()!=target.read_bytes():
        shutil.copyfile(source, target)

from join import join, replay, focused
from verdict import complete, OPTIONS

def build():
    abi.mkdir(exist_ok=True)
    run(laser,"build",src,"--release","--lean","--emit-abi",abi,"--static-lib",abi/"libregions.a")

def reset():
    def ignore(path,entries):
        return {".git","target"} if Path(path)==rust else set()
    shutil.copytree(rust,ws,symlinks=True,ignore=ignore)
    for path in Path("oracle").glob("*.rs"):
        install(path,crate/"examples"/path.name)

def digest(data):
    return hashlib.sha256(data.encode()).hexdigest()

def verify():
    global section
    section=report["rung1"]={}
    proof=json.loads(run(laser,"verify",src,"--lean","--json"))
    assert proof["ok"] and proof["lean_certify_ok"]
    n=proof["lean_approved_sites"]
    section.update(approved=n,residual=proof["lean_total_sites"]-n)
    build()

def save(name):
    assert compiler_id()==(compiler,binary), "Compiler changed during run"
    output=work/name
    with tempfile.NamedTemporaryFile(dir=work,mode="w",delete=False) as f:
        json.dump(report,f,indent=2)
        f.write("\n")
    os.replace(f.name,output)
    print("Evidence",output)

def check_base():
    published=sorted(Path("../../base/snapshot").glob("[0-9][0-9][0-9]"), reverse=True)
    matches={}
    for file in sorted(Path("vendor/base").rglob("*.lsrk")):
        name=file.relative_to("vendor/base")
        data=file.read_bytes()
        snapshot=next((d.name for d in published
                       if (d/name).is_file() and (d/name).read_bytes()==data), None)
        if not published or snapshot != published[0].name:
            raise ValueError(f"{file} differs from the newest base snapshot")
        print(f"{file} matches base {snapshot}", flush=True)
        matches[str(name)]=snapshot
    if not matches:
        raise ValueError("Missing vendor/base sources")
    return matches

def check_dependencies():
    sources={"core":"../core","core-eval":"../core-eval","num":"../../num",
             "plan":"../../plan","js-value":"../../js/value"}
    hashes={}
    for path in sorted(Path("vendor").rglob("*.lsrk")):
        group=path.parts[1]
        if group=="base":
            continue
        upstream=Path(sources[group])/path.relative_to(Path("vendor") / group)
        if path.read_bytes()!=upstream.read_bytes():
            raise ValueError(f"{path} differs from {upstream}")
        hashes[str(path)]=hashlib.sha256(path.read_bytes()).hexdigest()
    return hashes

report["dependency_sha256"]=check_dependencies()
report["base_snapshots"]=check_base()
raw=join()
src.write_text(raw)
report["source_sha256"]=digest(raw)
if sys.argv[1:]==["k"]:
    del report["rung2"],report["rust_pin"]
    verify()
    save("k-only.json")
    sys.exit()

rust=Path(os.environ["RUST_TREE"])
if not report["rust_pin"]:
    report["rust_pin"]=subprocess.check_output(["git","-C",rust,"rev-parse","HEAD"],text=True).strip()
if target.is_relative_to(rust) or target.is_relative_to(root) or root.is_relative_to(work):
    raise ValueError("Use a private target outside the input trees")
copies=tempfile.TemporaryDirectory(dir=work)
copies_dir=Path(copies.name)
ws=copies_dir/"reference"
crate=ws/"engine/core-regions"

reset()
report["rustc"]=run("rustc","--version",cwd=ws).strip()
pinned=re.search(r'(?m)^channel\s*=\s*"([^"]+)"',(rust/"rust-toolchain.toml").read_text())[1]
assert report["rustc"].split()[1]==pinned, report["rustc"]
original=(rust/"engine/core-regions/src/template/delivered.rs").read_text()
body=original[original.index("    fn body("):original.index("    /// Each instruction")]
install(Path("oracle/adapter/projection.rs"),crate/"examples/harvest/projection.rs")
install(Path("oracle/adapter/plan.rs"),crate/"examples/harvest/plan.rs")
template=(rust/"engine/core-regions/src/template.rs").read_text()
(crate/"examples/harvest/predicates.rs").write_text(template[template.index("fn is_literal_code("):template.index("/// The panel link")])
(crate/"examples/harvest").mkdir(exist_ok=True)
(crate/"examples/harvest/body.rs").write_text(body)
lib=(rust/"engine/core-regions/src/lib.rs").read_text()
harvest=crate/"examples/harvest"
install(Path("oracle/harvest/scaling.rs"),harvest/"scaling.rs")
from harvest import decisions, schedules, properties, charges
charges(harvest,(rust/'engine/core-regions/src/gated.rs').read_text())
properties(harvest,lib)
schedules(harvest,template)
decisions(harvest,lib,template)
(harvest/"counts.rs").write_text(lib[lib.index("fn counted<"):lib.index("pub mod mounted;")])
(harvest/"own.rs").write_text(original[original.index("fn own_with("):original.index("impl Forest {")])
held=template[template.index("let held = match *p.code(r.subject)"):template.index("                Ok(Region {",template.index("let held = match *p.code(r.subject)"))]
(harvest/"held.rs").write_text("fn held(p:&exact_plan::Plan, code:&[u8])->bool {"+held.replace("p.code(r.subject)","code")+"held }")
cargo = ["--offline","--locked","-p","exact-core-regions"]
if sys.argv[1:]==["bench"]:
    build()
    os.environ["REGIONS_BINDING"]=str(abi/"regions.rs")
    os.environ["REGIONS_ADAPTER"]=str(Path("oracle/adapter").resolve())
    run("cargo","rustc",*cargo,"--release","--example","bench","--","-L",abi,cwd=ws)
    print(run(Path(os.environ["CARGO_TARGET_DIR"])/"release/examples/bench"))
    sys.exit()
# Distinguish example inputs even when Cargo still remembers a disposable
# workspace with a different path and an earlier set of vectors.
vector_id=digest(Path("oracle/vectors.rs").read_text())
run("cargo","rustc",*cargo,"--features","app-modules","--example","vectors",
    "--","--cfg","regions_reference_"+vector_id,cwd=ws)
program = Path(os.environ["CARGO_TARGET_DIR"])/"debug/examples/vectors"
vectors = run(program)
(work/"vectors.lsrk").write_text(vectors)
assert vectors==Path("oracle/vectors.lsrk").read_text(), "Rust vectors changed"
section.update(vectors_sha256=digest(vectors), comparisons=vectors.count("if "))
suite = Path("oracle/private.lsrk").read_text()+"\n"+vectors
test = work/"test.lsrk"
test.write_text(replay(raw))
from audit import audit
report["audit"]=audit(raw+suite)
verdict=complete(run(laser,"test",test,*OPTIONS),test)
section["test_report_version"]=verdict["test_report_version"]
assert verdict["ok"] and verdict["passed"]==suite.count("pub fn test_")>0
assert set(verdict["arms"])=={"native-o3","native-asan-ubsan","pilot"}
section.update(tests=verdict["passed"],arms=verdict["arms"],rejected=[])
def reject_mutant(pair):
    index,line=pair
    file,case,old,new=(s.replace(r"\n", "\n").replace(r"\t", "\t") for s in line.split("\t"))
    assert file in Path("order").read_text().split()
    unit=Path(file).read_text()
    assert unit.count(old)==1 and raw.count(unit)==1, (file,old)
    changed=raw.replace(unit,unit.replace(old,new),1)
    mutant=work/f"mutant{index}.lsrk"
    # Retain the assigned test and its transitive declarations. A passing
    # build of the entire unmodified suite is required above.
    subset=focused(changed+suite,case=case)
    assert subset!=focused(raw+suite,case=case), (file,case,old)
    assert subset.count("pub fn test_")==1
    mutant.write_text(subset)
    args=[laser,"test",str(mutant),*OPTIONS]
    cmd=command(args)
    print(cmd,flush=True)
    p=subprocess.run(args,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    mutant.with_suffix(".log").write_text(p.stdout)
    assert p.returncode, (line,p.stdout[-500:])
    result=complete(p.stdout,mutant,True)
    assert result["failed"] and set(result["arms"])==set(verdict["arms"]),line
    return cmd,[case,old,new,result["failed"]]

# Separate input files and result logs. Only the main thread writes evidence.
seeds=Path("oracle/mutations.tsv").read_text().splitlines()
with ThreadPoolExecutor(max_workers=2) as pool:
    for cmd,rejected in pool.map(reject_mutant,enumerate(seeds)):
        section["commands"].append(cmd)
        section["rejected"].append(rejected)
# kmutate is an external sampler. Replay all changed survivors from the
# committed campaign locally so an independent build needs no lane tools.
section["kmutate"]=json.loads(run("python3","oracle/recheck.py").splitlines()[-1])
verify()
section=report["generated"]={}
os.environ["REGIONS_BINDING"]=str(abi/"regions.rs")
run("cargo","rustc",*cargo,"--features","app-modules","--release","--example","generated","--","-L",abi,
    "--cfg","regions_generated_"+digest(Path("oracle/generated.rs").read_text()+raw+binary),cwd=ws)
stats=run(target/"release/examples/generated").strip()
summary={k:int(v) for k,v in re.findall(r"(\w+)=(\d+)",stats)}
assert summary["cases"]>=summary["arguments"]>=1_000_000
section.update(chains=summary["chains"],release_counts=summary["release_counts"],seed=summary["seed"],generator_sha256=digest(Path("oracle/generated.rs").read_text()))
section["comparisons"]={name:summary["cases"] for name in (
    "cr_own(index=true)","cr_own(index=false)","cr_resource","cr_literal_argument",
    "cr_external","cr_held","cr_next","cr_numbered","cr_named_event","cr_prepare")}
section["comparisons"]["cr_argument"]=summary["arguments"]
section=report["wasm32"]={}
wasm=work/"regions.wasm"
run(laser,"build",test,"--target=wasm32","--lean","--release","-o",wasm)
count=int(run("node","oracle/wasm.js",wasm).split()[-1])
assert count==verdict["passed"]
section.update(passed=count)
from integrate import integrate
section=report["rung3"]={"scope":"partial adapter"}
ws=copies_dir/"exact"
crate=ws/"engine/core-regions"
reset()
assert run("rustc","--version",cwd=ws).strip()==report["rustc"]
integrate(run, section, abi, ws, work)
from runtime import coverage, functions
functions(report,work)
coverage(report,rust)
report["scaffolding_lines"]={"check.sh":Path("check.sh").read_bytes().count(b"\n")}
for f in sorted(Path("oracle").rglob("*")):
    if f.suffix in {".rs",".py",".js",".lsrk",".tsv"}:
        report["scaffolding_lines"][str(f)]=f.read_bytes().count(b"\n")
save("evidence.json")
