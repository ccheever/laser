"""Build a scratch copy to link the unchanged oracle, then replace only the library."""
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
lane = Path(os.environ["LANE_ROOT"])
scratch = lane / "scratch"
path = root.relative_to(lane / "laser/examples/exact3")
name = path.parts[0]
gpu = name == "gpu"
workspace = scratch / name
original = lane / "rust" / ("gpu" if gpu else "")
if not workspace.exists():
    shutil.copytree(original, workspace, symlinks=True)
crate = workspace / (path.relative_to("gpu") if gpu else path)
reference = lane / "rust" / path
package = re.search(r'name = "([^"]+)"', (reference/"Cargo.toml").read_text())[1]
work = scratch / (name + "-checks")
work.mkdir(exist_ok=True)
laser = os.environ["LASER"]
abi = work / "abi"
src = work / (name + ".lsrk")
os.environ.update(K_ABI=str(abi), K_WORK=str(work), K_REFERENCE=str(reference))
report = dict(rust_pin="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
              compiler_pin=(Path(os.environ["KPORT"])/"compiler-pin").read_text().strip(),
              host=platform.platform(), package=package)
cargo = ["--manifest-path", crate/"Cargo.toml", "--offline", "--locked"]
def run(*args, reject=False):
    cmd = shlex.join(list(map(str,args))).replace(str(lane),"$LANE_ROOT").replace(laser,"$LASER")
    section.setdefault("commands",[]).append(cmd)
    print(cmd, flush=True)
    p = subprocess.run(args,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/"last.log").write_text(p.stdout)
    if bool(p.returncode) != reject:
        raise RuntimeError(p.stdout[-4000:])
    return p.stdout

def install(src, dest):
    dest.parent.mkdir(exist_ok=True,parents=True)
    if not dest.exists() or dest.read_bytes()!=src.read_bytes():
        shutil.copyfile(src,dest)

def clean():
    for target in (reference/"src").rglob("*.rs"):
        install(target, crate / target.relative_to(reference))
    install(reference/"Cargo.toml",crate/"Cargo.toml")
    (crate/"build.rs").unlink(missing_ok=True)

def build():
    if abi.exists(): shutil.rmtree(abi)
    run(laser,"build",src,"--target=native64","--release","--lean","--emit-abi",abi,"--static-lib",abi/"libport.a")

def sha(text):
    return hashlib.sha256(text.encode()).hexdigest()

def test():
    global section
    section = report["rung2"] = {}
    ex = "vectors_"+name
    install(Path("oracle/vectors.rs"),crate/f"examples/{ex}.rs")
    run("cargo","build",*cargo,"--example",ex)
    vectors = run(Path(os.environ["CARGO_TARGET_DIR"])/"debug/examples"/ex)
    (work/"vectors.lsrk").write_text(vectors)
    section["vectors_sha256"]=sha(vectors)
    section["vectors"]=vectors.count("pub fn test_")
    test = work/"test.lsrk"
    test.write_text(raw+vectors)
    verdict=json.loads(run(laser,"test",test,"--json"))
    assert verdict["ok"] and verdict["passed"]==section["vectors"]>0
    assert set(verdict["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    section.update(tests=verdict["passed"],arms=verdict["arms"],rejected=[])
    for line in Path("oracle/mutations.tsv").read_text().splitlines():
        old,new=line.split("\t")
        assert old in raw,old
        mutant=work/"mutant.lsrk"
        mutant.write_text(raw.replace(old,new,1)+vectors)
        result=json.loads(run(laser,"test",mutant,"--json",reject=True))
        assert result["failed"]
        section["rejected"].append([old,new,result["failed"]])
    section=report["rung1"]={}
    proof=json.loads(run(laser,"verify",src,"--target=native64","--lean","--json"))
    assert proof["ok"] and proof["lean_certify_ok"]
    n=proof["lean_approved_sites"]
    section.update(approved=n,residual=proof["lean_total_sites"]-n)
    build()
    section=report["wasm32"]={}
    wasm=work/"port.wasm"
    run(laser,"build",test,"--target=wasm32","--wasm-ld-arg","-z,stack-size=1048576","--lean","--release","-o",wasm)
    count=int(run("node","oracle/wasm.js",wasm).split()[-1])
    assert count==verdict["passed"]
    section.update(passed=count)

raw="".join(re.sub(r"(?m)^from .*\n","",Path(f).read_text())+"\n" for f in Path("order").read_text().splitlines())
src.write_text(raw)
report["source_sha256"]=sha(raw)
def harvest():
    case=(reference/"tests/protocol.rs").read_text()
    declarations="\n".join(re.findall(r'(?m)^const .*?;$',case))
    for name,scope,kind in [("EXTERNAL","authorization_refuses_external","&str"),("CUSTOM","authorization_accepts_only","(&str,u16)"),("LOOPBACK","authorization_accepts_explicit","&str")]:
        group=case.split("fn "+scope)[1].split(" in [",1)[1].split("] {",1)[0]
        declarations+=f"\nconst {name}:&[{kind}]=&[{group}];"
    (work/"inputs.rs").write_text(declarations)
harvest()
clean()
test()
Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
