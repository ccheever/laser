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
    (crate/f"examples/bench_{name}.rs").unlink(missing_ok=True)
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
    run("cargo","build",*cargo,"--bin","exact-auth-idp","--example",ex)
    vectors = run(Path(os.environ["CARGO_TARGET_DIR"])/"debug/examples"/ex)
    section["provider_requests"]=vectors.count("if id_respond(")
    section["oracle_cases"]=vectors.count("pub fn test_")
    vectors+=Path("oracle/private.lsrk").read_text()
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
        assert raw.count(old)==1,old
        mutant=work/"mutant.lsrk"
        # For each isolated seed, run its relevant vectors against the same
        # production functions. Skip unrelated test functions on mutation runs.
        prefix = None
        if old in Path("cli.lsrk").read_text(): prefix="cli"
        if old in Path("wire.lsrk").read_text(): prefix="read|write|short"
        if old in Path("service.lsrk").read_text(): prefix="hold|shutdown"
        if old.startswith("n<8"): prefix="deadline"
        selected=vectors
        source=raw
        if prefix:
            selected="".join(x for x in re.split(r"(?=pub fn test_)",vectors) if re.match("pub fn test_id_("+prefix+")",x))
            if prefix=="cli": source=raw[:raw.index("// Percent decoding")]+Path("cli.lsrk").read_text()
            if prefix=="hold|shutdown": source=raw[:raw.index("// Percent decoding")]+Path("service.lsrk").read_text()
        mutant.write_text(source.replace(old,new,1)+selected)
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
def rust_tests(pkg):
    result=run("cargo","test",*cargo,"-p",pkg,"--no-fail-fast","--","--test-threads=1")
    counts=re.findall(r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored",result)
    assert counts
    section[pkg]=dict(passed=sum(int(a) for a,b in counts),ignored=sum(int(b) for a,b in counts))


def bench():
    global section
    section={}
    build()
    ex="bench_"+name
    install(Path("oracle/bench.rs"),crate/f"examples/{ex}.rs")
    run("cargo","rustc",*cargo,"--release","--example",ex,"--","-Lnative="+str(abi),"-lstatic=port")
    result=run("/usr/bin/time","-f","peak_RSS_KiB,%M",Path(os.environ["CARGO_TARGET_DIR"])/"release/examples"/ex)
    print(result)
    Path("oracle/bench.csv").write_text("workload,iterations,round,rust_ns,k_ns\n"+result)

def main():
    global section
    clean()
    if sys.argv[1:]==["bench"]:
        bench()
        return
    if sys.argv[1:]==["integrate"]:
        saved=json.loads(Path("evidence.json").read_text())
        assert saved["source_sha256"]==report["source_sha256"]
        report.update(saved)
    else:
        test()
    section=report["rung3"]={}
    try:
        integrate()
    except Exception as exc:
        section["failure"]=str(exc)
        raise
    finally:
        Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")

def integrate():
    install(Path("oracle/adapter/build.rs"),crate/"build.rs")
    install(Path("oracle/adapter/cli.rs"),crate/"src/bin/exact-auth-idp.rs")
    types=(reference/"src/lib.rs").read_text().split("/// Refresh answers")[0]
    types=types[types.index("use std::io;"):]
    (crate/"src/lib.rs").write_text(types+Path("oracle/adapter/lib.rs").read_text()+
        '\n#[cfg(test)] mod protocol;\n#[cfg(test)] mod wire;\n')
    wire=(reference/"src/wire.rs").read_text()
    (crate/"src/wire.rs").write_text(wire[wire.index("pub struct Request"):wire.index("impl Response")])
    protocol=(reference/"src/protocol.rs").read_text()
    tests=protocol[protocol.index("#[cfg(test)]\n#[test]"):]
    (crate/"src/protocol.rs").write_text(Path("oracle/adapter/private.rs").read_text()+"\n"+tests)
    section["private_tests_sha256"]=sha(tests)
    (crate/"examples/vectors_auth.rs").unlink(missing_ok=True)
    rust_tests(package)
    rust_tests("exact-auth-oauth")

main()
