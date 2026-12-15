import os, platform, hashlib, subprocess, sys, json, shutil, shlex, tempfile, re
from pathlib import Path

root = Path.cwd()
target = Path(os.environ["CARGO_TARGET_DIR"]).absolute()
work = target / "archive"
work.mkdir(parents=True, exist_ok=True)
os.environ.update(TMPDIR=str(work), CARGO_PROFILE_TEST_DEBUG="0", CARGO_PROFILE_DEV_DEBUG="0")
laser = os.environ["LASER"]
abi = work / "abi"
ws = work / "workspace"
src = work / "port.lsrk"
mode = sys.argv[1:] or ["all"]
pin = "K_PIN" if os.environ.get("K_PIN") else "LASER_PIN"
report = dict(compiler_pin=subprocess.check_output(["printenv",pin],text=True).strip(),
    compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
    rust_pin=os.environ.get("EXACT3_PIN") or os.environ["RUST_PIN"],
    rustc=subprocess.check_output(["rustc","--version"],text=True).strip(),
    tools=["printenv "+pin,"rustc --version"],host=platform.platform())
assert report["rustc"].startswith("rustc 1.100.1 ")
section = report["rung1"] = {}

def run(*args, cwd=root, fail=False):
    cmd=shlex.join(list(map(str,args))).replace(str(target),"$CARGO_TARGET_DIR").replace(laser,"$LASER")
    section.setdefault("commands",[]).append(cmd)
    print(cmd,flush=True)
    p=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/"last.log").write_text(p.stdout)
    if bool(p.returncode)!=fail:
        raise RuntimeError(p.stdout[-4000:])
    return p.stdout

def join():
    parts=[Path(os.getenv("SES_TYPES","../types.lsrk"))]+list(map(Path,Path("sources.order").read_text().split()))
    return "".join(re.sub("^from .*\n","",f.read_text(),flags=re.M)+"\n" for f in parts)

def build(raw):
    src.write_text(raw)
    if abi.exists(): shutil.rmtree(abi)
    proof=json.loads(run(laser,"verify",src,"--lean","--json"))
    assert proof["ok"] and proof["lean_certify_ok"]
    section.update(approved=proof["lean_approved_sites"],residual=proof["lean_total_sites"]-proof["lean_approved_sites"])
    run(laser,"build",src,"--release","--lean","--emit-abi",abi,"--static-lib",abi/"libport.a")

def oracle():
    tree=Path(os.environ["RUST_TREE"]).absolute()
    rust=(tree/"session/src/abandoned.rs").read_text()
    report["source_sha256"]=hashlib.sha256(rust.encode()).hexdigest()
    fixture=rust.split("    use super::*;\n")[-1].split("    #[test]")[0]
    code="use exact_session::api;\nmod reference {\n"+rust+"\nuse super::ffi;\n"+fixture+Path("oracle/harvest.rs").read_text()
    code+="\nmod values {\n"+Path("oracle/adapter/values.rs").read_text()+"\n}\n"+Path("oracle/codec.rs").read_text()
    code+=Path("oracle/generated.rs").read_text()+Path("oracle/bulk.rs").read_text()
    code+='\n}\ninclude!("abi/port.rs");\nfn main(){ reference::run() }\n'
    if not ws.exists():
        shutil.copytree(tree,ws,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
    for name in ["session/src/abandoned.rs","session/Cargo.toml","Cargo.lock"]:
        if (ws/name).read_bytes()!=(tree/name).read_bytes(): shutil.copyfile(tree/name,ws/name)
    main=ws/"session/examples/harvest.rs"
    main.parent.mkdir(exist_ok=True)
    main.write_text(code.replace('include!("abi/port.rs")','include!(env!("SES_BINDINGS"))'))
    os.environ["SES_BINDINGS"]=str(abi/"port.rs")
    run("cargo","rustc","--offline","--locked","-p","exact-session","--example","harvest","--",
        "-Copt-level=3","-L",abi,"-lstatic=port",cwd=ws)
    return target/"debug/examples/harvest"

def replay(raw,path,fail=False):
    path.write_text(raw)
    reply=json.loads(run(laser,"test",path,"--json",fail=fail))
    if fail:
        assert reply["failed"]>0
    else:
        assert reply["ok"] and reply["passed"]==raw.count("pub fn test_")>0
        assert set(reply["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    return reply

def bench(exe):
    rows=[]
    for i in range(9):
        pair={}
        for arm in (["k","rust"] if i%2 else ["rust","k"]):
            ns,checksum,count,kib=map(int,subprocess.check_output([exe,"bench",arm]).split())
            pair[arm]=dict(ns=ns,process_peak_kib=kib or None,checksum=checksum,count=count)
        assert pair["k"]["checksum"]==pair["rust"]["checksum"]
        rows.append(pair)
        print(json.dumps(pair))
    (work/"bench.json").write_text(json.dumps(rows,indent=2)+"\n")

raw=join()
trace=Path("oracle/trace.lsrk").read_text()
if mode==["replay"]:
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        replay(raw+trace+Path("oracle/vectors.lsrk").read_text()+Path("oracle/private.lsrk").read_text(),Path(tmp)/"test.lsrk")
    sys.exit()
build(raw)
if mode==["build"]: sys.exit()
section=report["rung2"]={}
exe=oracle()
if mode==["bench"]: bench(exe); sys.exit()
vectors=run(exe)
vp=Path("oracle/vectors.lsrk")
(work/"vectors.lsrk").write_text(vectors)
if mode==["harvest"]: sys.exit()
assert vp.read_text()==vectors
vectors=trace+vectors+Path("oracle/private.lsrk").read_text()
answer=replay(raw+vectors,work/"test.lsrk")
section.update(tests=answer["passed"],arms=answer["arms"],vectors_sha256=hashlib.sha256(vectors.encode()).hexdigest())
section["rejected"]=[]
for fault in Path("oracle/mutants.tsv").read_text().splitlines():
    old,new=fault.split("\t")
    assert old in raw
    replay(raw.replace(old,new,1)+vectors,work/"fault.lsrk",True)
    section["rejected"].append(fault)
section=report["wasm32"]={}
wasm=work/"port.wasm"
run(laser,"build",work/"test.lsrk","--target=wasm32","--lean","--release","--wasm-ld-arg","-zstack-size=1048576","-o",wasm)
section["passed"]=int(run("node","oracle/wasm.js",wasm))
assert section["passed"]==answer["passed"]
Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
