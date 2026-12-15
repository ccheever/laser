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
from pathlib import Path

lane = Path(os.environ.get("LANE_ROOT",Path(os.environ["TMPDIR"]).parent))
laser = os.environ["LASER"]
work = Path(os.environ["TMPDIR"]) / "regions"
work.mkdir(exist_ok=True)
rust = Path(os.environ["RUST_TREE"]).resolve()
ws = work / "reference"
crate = ws / "engine/core-regions"
abi = work / "abi"
src = work / "regions.lsrk"
report = dict(rust_pin=os.environ.get("EXACT3_PIN","fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f"),
              compiler_pin=os.environ.get("K_PIN","dc92ac9bdf9c69cb80b57c2959c232341494323a"),
              host=platform.platform(), package="exact-core-regions")
section = report["rung2"] = {}

def run(*args, reject=False, cwd=None):
    cmd = shlex.join(list(map(str,args))).replace(str(lane),"$LANE_ROOT").replace(laser,"$LASER")
    if cwd:
        cmd = "cd "+str(cwd).replace(str(lane),"$LANE_ROOT")+" && "+cmd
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

def join():
    # Select whole unmodified declarations and their transitive dependencies.
    parts = {}
    for file in sorted(Path("vendor").glob("*/*.lsrk")):
        for part in re.split(r"(?m)(?=^(?:pub )?(?:const|fn|record|sum) )",file.read_text()):
            match = re.match(r"(?:pub )?(?:const|fn|record|sum) (\w+)",part)
            if match:
                assert match[1] not in parts,match[1]
                parts[match[1]] = re.sub(r"(?m)^@export_abi\n?", "", part).rstrip()+"\n"
    main = "\n".join(Path(f).read_text() for f in Path("order").read_text().split())
    found = {}
    def include(body):
        for name in re.findall(r"\b\w+\b",body):
            if name in parts and name not in found:
                found[name] = ""
                include(parts[name])
                found[name] = parts[name]
    include(main)
    return "\n".join(found.values())+"\n"+main+"\n"

def build():
    abi.mkdir(exist_ok=True)
    run(laser,"build",src,"--release","--lean","--emit-abi",abi,"--static-lib",abi/"libregions.a")

def reset():
    if not ws.exists():
        run("cp","-cR" if sys.platform=="darwin" else "-R",rust,ws)
    for path in (rust/"engine/core-regions/src").rglob("*.rs"):
        install(path,ws/path.relative_to(rust))
    (crate/"build.rs").unlink(missing_ok=True)
    for path in Path("oracle").glob("*.rs"):
        install(path,crate/"examples"/path.name)

def digest(data):
    return hashlib.sha256(data.encode()).hexdigest()

reset()
original=(rust/"engine/core-regions/src/template/delivered.rs").read_text()
body=original[original.index("    fn body("):original.index("    /// Each instruction")]
install(Path("oracle/adapter/projection.rs"),crate/"examples/harvest/projection.rs")
install(Path("oracle/adapter/plan.rs"),crate/"examples/harvest/plan.rs")
template=(rust/"engine/core-regions/src/template.rs").read_text()
(crate/"examples/harvest/predicates.rs").write_text(template[template.index("fn is_literal_code("):template.index("/// The panel link")])
(crate/"examples/harvest").mkdir(exist_ok=True)
(crate/"examples/harvest/body.rs").write_text(body)
raw = join()
src.write_text(raw)
report["source_sha256"]=digest(raw)
cargo = ["--offline","--locked","-p","exact-core-regions"]
if sys.argv[1:]==["bench"]:
    build()
    os.environ["REGIONS_BINDING"]=str(abi/"regions.rs")
    run("cargo","rustc",*cargo,"--release","--example","bench","--","-L",abi,cwd=ws)
    print(run(Path(os.environ["CARGO_TARGET_DIR"])/"release/examples/bench"))
    sys.exit()
run("cargo","build",*cargo,"--features","app-modules","--example","vectors",cwd=ws)
program = Path(os.environ["CARGO_TARGET_DIR"])/"debug/examples/vectors"
vectors = run(program)
(work/"vectors.lsrk").write_text(vectors)
assert vectors==Path("oracle/vectors.lsrk").read_text(), "Rust vectors changed"
section.update(vectors_sha256=digest(vectors), comparisons=vectors.count("if "))
suite = Path("oracle/private.lsrk").read_text()+"\n"+vectors
test = work/"test.lsrk"
test.write_text(raw+suite)
from audit import audit
report["audit"]=audit(raw+suite)
verdict=json.loads(run(laser,"test",test,"--json"))
assert verdict["ok"] and verdict["passed"]==suite.count("pub fn test_")>0
assert set(verdict["arms"])=={"native-o3","native-asan-ubsan","pilot"}
section.update(tests=verdict["passed"],arms=verdict["arms"],rejected=[])
def reject_mutant(pair):
    index,line=pair
    case,old,new=line.split("\t")
    assert old in raw,old
    mutant=work/f"mutant{index}.lsrk"
    chunks = re.split(r"(?m)(?=^(?:pub )?fn )",suite)
    subset="".join(f for f in chunks if not f.startswith("pub fn test_") or f.startswith("pub fn test_cr_"+case+"("))
    assert subset.count("pub fn test_")==1
    mutant.write_text(raw.replace(old,new,1)+subset)
    args=[laser,"test",str(mutant),"--json"]
    command=shlex.join(args).replace(str(lane),"$LANE_ROOT").replace(laser,"$LASER")
    print(command,flush=True)
    p=subprocess.run(args,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    mutant.with_suffix(".log").write_text(p.stdout)
    assert p.returncode, (line,p.stdout[-500:])
    result=json.loads(p.stdout)
    assert result["failed"] and set(result["arms"])==set(verdict["arms"]),line
    return command,[case,old,new,result["failed"]]

# Separate input files and result logs. Only the main thread writes evidence.
seeds=Path("oracle/mutations.tsv").read_text().splitlines()
with ThreadPoolExecutor(max_workers=2) as pool:
    for cmd,rejected in pool.map(reject_mutant,enumerate(seeds)):
        section["commands"].append(cmd)
        section["rejected"].append(rejected)
section=report["rung1"]={}
proof=json.loads(run(laser,"verify",src,"--lean","--json"))
assert proof["ok"] and proof["lean_certify_ok"]
n=proof["lean_approved_sites"]
section.update(approved=n,residual=proof["lean_total_sites"]-n)
build()
section=report["wasm32"]={}
wasm=work/"regions.wasm"
run(laser,"build",test,"--target=wasm32","--lean","--release","-o",wasm)
count=int(run("node","oracle/wasm.js",wasm).split()[-1])
assert count==verdict["passed"]
section.update(passed=count)
from integrate import integrate
section=report["rung3"]={"scope":"partial adapter"}
ws=work/"exact"
crate=ws/"engine/core-regions"
reset()
integrate(run, section, abi, ws, work)
report["scaffolding_lines"]={"check.sh":len(Path("check.sh").read_text().splitlines())}
for f in sorted(Path("oracle").rglob("*")):
    if f.suffix in {".rs",".py",".js",".lsrk",".tsv"}:
        report["scaffolding_lines"][str(f)]=len(f.read_text().splitlines())
Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
