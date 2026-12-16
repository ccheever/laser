"""Shared runner for small game boundaries. All generated files live in the target tree."""
import csv, hashlib, importlib.util, json, os, platform, re, resource, shutil, subprocess, sys, tempfile
from pathlib import Path as P

here = P.cwd()
shared = P(__file__).resolve().parent
exact = shared.parents[3]
spec = importlib.util.spec_from_file_location("config", here/"oracle/config.py")
c = importlib.util.module_from_spec(spec)
spec.loader.exec_module(c)
mode = sys.argv[1] if len(sys.argv)>1 else "check"
env = os.environ
target = P(env["CARGO_TARGET_DIR"]).resolve()
work = target/"tiny"/c.name
work.mkdir(exist_ok=True,parents=True)
if mode in ("mutant","native-mutant"):
    work = P(tempfile.mkdtemp(dir=work))
env.update(TMPDIR=str(work), CARGO_PROFILE_DEV_OPT_LEVEL="0", CARGO_PROFILE_DEV_DEBUG="0",
           CARGO_PROFILE_RELEASE_LTO="false", CARGO_NET_OFFLINE="true", TINY_OVERFLOW="yes")
root = P(env.get("RUST_TREE","")).resolve()
laser = env["LASER"]
rust_path = next(csv.DictReader(open("coverage.csv")))["rust_path"].split("/")
rel = "/".join(rust_path[:3])
package = "exact-"+rel.replace("/","-")
evidence = dict(crate=rel,host=platform.platform(),commands=[],counts={},tests={})
counts = evidence["counts"]

def clean(msg):
    for path, label in [(str(work),"$WORK"),(str(target),"$CARGO_TARGET_DIR"),(str(shared),"$DRIVER"),
                        (str(here),"$CRATE"),(str(exact),"$EXACT3"),(str(root),"$RUST_TREE"),(laser,"$LASER")]:
        msg = msg.replace(path,label)
    return msg

def run(*cmd, reject=False, quiet=False):
    args = list(map(str,cmd))
    display = clean(" ".join([P(args[0]).name if args[0].endswith("llvm-ar") else args[0],*args[1:]]))
    if not quiet: print(display[:170],flush=True)
    r = subprocess.run(args,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
    evidence["commands"].append([display,r.returncode])
    if (r.returncode==0)==reject:
        print(r.stdout[-3000:],r.stderr[-5000:])
        raise RuntimeError(display[:250])
    return r.stdout if r.stdout else r.stderr

def read(name):
    return P("vendor/"+name+".lsrk").read_text()

def body(full=False):
    return (c.prefix(read) if full else getattr(c, "replay_prefix", c.prefix)(read))+"\n"+P(c.name+".lsrk").read_text()

def build(text, stem):
    src=work/(stem+".lsrk")
    src.write_text(text)
    out=work/(stem+".wasm")
    run(laser,"build",src,"--release","--lean","--target=wasm32","-o",out)
    return out

def replay(text, stem="vectors", reject=False):
    wasm=build(text,stem)
    result=run("node",shared/"replay.mjs",wasm,reject=reject)
    if reject:
        assert "Error: laser_test_" in result, result
    else: return int(result)

vectors=P("oracle/vectors.lsrk")
def recorded():
    files=[vectors]+[P("oracle/"+f) for f in getattr(c,"more",[])]
    return "".join(p.read_text() for p in files)
if mode=="mutant":
    try: replay(body()+"\n"+recorded())
    finally: shutil.rmtree(work)
    sys.exit()

def native():
    abi=work/"abi"
    abi.mkdir(exist_ok=True)
    src=work/(c.name+".lsrk")
    src.write_text(body(True))
    output=run(laser,"build",src,"--release","--lean","--emit-abi",abi)
    m=re.search(r"(\d+)/(\d+) CheckIr sites approved by Lean(?:, (\d+) residual)?",output)
    assert m,output
    counts["lean_approved"],counts["sites"],counts["residual"]=map(int,m.groups("0"))
    obj=re.search(r"obj: (.+)",output)
    assert obj,output
    archive=work/("libtiny"+c.name+".a")
    archive.unlink(missing_ok=True)
    shutil.copyfile(obj.group(1),work/"port.o")
    run("llvm-ar" if shutil.which("llvm-ar") else "ar","rcs",archive,work/"port.o")
    env["TINY_ABI"]=str(abi/(c.name+".rs"))
    build(body(True),c.name)

def rustc(src,out,libs=None,flags=(),link=False,reject=False):
    args=["rustc","--edition=2021","-C","overflow-checks=yes",src,"-o",out,*flags]
    if libs is not None:
        for d in sorted(paths): args+=["-L","dependency="+str(d)]
        for n,p in sorted(libs.items()): args+=["--extern",n+"="+str(p)]
    if link: args+=["-L","native="+str(work),"-l","static=tiny"+c.name]
    return run(*args,reject=reject)

def cargo(action,packages,*flags):
    return run("cargo",action,"--locked","--offline","--manifest-path",root/c.workspace/"Cargo.toml",
               *[w for pkg in packages for w in ("-p",pkg)],*flags)

def deps():
    data=cargo("build",c.packages,"--lib","--message-format=json")
    libs={}
    for line in data.splitlines():
        row=json.loads(line)
        if row.get("reason")!="compiler-artifact": continue
        for file in row["filenames"]:
            p=P(file)
            if p.suffix in (".rlib",".so",".dylib",".dll"): paths.add(p.parent)
            if p.suffix==".rlib" and row["target"]["name"].startswith("exact_"):
                libs[row["target"]["name"]]=p
    return libs

def tests(name,stdout):
    found=re.findall(r"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored",stdout)
    assert found,stdout[-800:]
    passed,failed,ignored=map(sum,zip(*[list(map(int,f)) for f in found]))
    assert not failed
    evidence["tests"][name]=dict(passed=passed,ignored=ignored)
    return passed

def rustlib(name,src,libs,link=True):
    out=work/("lib"+name+".rlib")
    rustc(src,out,libs,["--crate-type=rlib","--crate-name",name],link)
    libs[name]=out

def integrate(libs):
    name=package.replace("-","_")
    libs.pop(name,None)
    adapter=P("oracle/adapter/lib.rs")
    rustlib(name,adapter,libs)
    if hasattr(c,"prepare"): c.prepare(globals(),libs)
    if hasattr(c,"skip"):
        assert harvest(libs)==stock,"adapter changed the Rust answers"
        counts["adapter_replays"]=len(getattr(c,"variants",[[]]))
        before,after=c.skip
        source=adapter.read_text()
        assert before in source
        fault=work/"skip.rs"
        fault.write_text(source.replace(before,after,1))
        skipped=dict(libs)
        skipped.pop(name)
        skipped_path=work/"bypass"
        skipped_path.mkdir(exist_ok=True)
        rlib=skipped_path/("lib"+name+".rlib")
        rustc(fault,rlib,skipped,["--crate-type=rlib","--crate-name",name],True)
        skipped[name]=rlib
        assert harvest(skipped)!=stock,"adapter bypass survived"
        counts["adapter_bypass_refused"]=1
    for path in c.tests:
        env["CARGO_MANIFEST_DIR"]=str(root/rel)
        exe=work/"suite"
        rustc(root/path,exe,libs,["--test"])
        assert tests(path,run(exe))>0
    if hasattr(c,"extra"): c.extra(globals(),libs)

def harvest(libs):
    outputs=[]
    for flags in getattr(c,"variants",[[]]):
        rustc("oracle/harvest.rs",work/"oracle",libs,flags)
        outputs.append(run(work/"oracle"))
    return "".join(outputs)

paths=set()
version=run(laser,"--version").strip()
evidence.update(compiler=version,laser_pin=re.search("git=([0-9a-f]+)",version)[1],
                rustc=run("rustc","--version").strip(),rust_pin=env["EXACT3_PIN"])
assert evidence["laser_pin"]==env["K_PIN"] and "1.100.1" in evidence["rustc"]
for k,v in c.vendors.items():
    path=exact/(v+".lsrk")
    if k.startswith("base/"):
        newest=max(p for p in (exact/"base/snapshot").iterdir() if p.name.isdigit())
        path=newest/path.name
        evidence["base_snapshot"]=newest.name
        print(k,newest.name)
    assert P("vendor/"+k+".lsrk").read_bytes()==path.read_bytes(),k
if P("vendor/base").exists():
    print(run("python3",exact/"base/refresh.py","vendor/base"))
def controls():
    import audit
    # A rejected control may terminate an extern C function.
    resource.setrlimit(resource.RLIMIT_CORE,(0,0))
    audit.audit(globals())
if mode in ("supplement","audit"):
    saved=work/"evidence.json"
    previous=json.loads(saved.read_text())
    for key in ("laser_pin","rust_pin","rustc","crate"):
        assert evidence[key]==previous[key]
    assert previous["vector_sha256"]==hashlib.sha256(recorded().encode()).hexdigest()
    if mode=="audit":
        controls()
        previous["controlled_sites"]=evidence["controlled_sites"]
    else: c.supplement(globals())
    previous["commands"].extend(evidence["commands"])
    previous["counts"].update(counts)
    saved.write_text(json.dumps(previous,indent=2)+"\n")
    print(counts)
    sys.exit()
if mode=="native-mutant":
    try:
        native()
        c.prepare_source(root,work,env)
        c.generated(globals(),4096)
        rustc("oracle/adapter/probe.rs",work/"probe",link=True)
        assert run(work/"probe")==recorded()
    finally: shutil.rmtree(work)
    sys.exit()
if mode!="record": native()
if mode=="build": sys.exit()
if mode=="bench":
    if hasattr(c,"prepare_source"): c.prepare_source(root,work,env)
    env["TINY_BENCH"]=str(here/"oracle/bench.rs")
    rustc(shared/"timing.rs",work/"timing",flags=["-O"],link=True)
    proc=subprocess.Popen([work/"timing",str(getattr(c,"iterations",100000))],stdout=subprocess.PIPE,text=True)
    pid,status,usage=os.wait4(proc.pid,0)
    proc.returncode=status
    assert status==0
    rss=usage.ru_maxrss*(1 if sys.platform=="darwin" else 1024)
    result=f"{c.workload} / paired process peak {rss} bytes / round 0 warmup\nround rust_ns k_ns control_ns sum\n"+proc.stdout.read()
    (work/"bench.txt").write_text(result)
    print(result)
    sys.exit()

if mode!="replay":
    assert env["RUST_TREE"]
    libs=deps() if c.packages else {}
    if hasattr(c,"reference"): c.reference(globals(),libs)
    env["CARGO_MANIFEST_DIR"]=str(root/rel)
    if hasattr(c,"prepare_source"): c.prepare_source(root,work,env)
    stock=harvest(libs)
    if mode=="record":
        if vectors.exists(): raise RuntimeError("Refuse to replace recorded answers")
        vectors.write_text(stock)
    assert stock==recorded(),"Rust answers changed"
    counts["vector_bytes"]=len(stock)
    evidence["vector_sha256"]=hashlib.sha256(stock.encode()).hexdigest()
    if mode=="record": sys.exit()
text=body()+"\n"+recorded()
counts["wasm"]=replay(text)
report=json.loads(run(laser,"test",work/"vectors.lsrk","--json","--pilot-fuel","50000000","--native-timeout-ms","3600000"))
assert report["ok"] and report["passed"]==counts["wasm"] and not report["failed"]
assert len(report["entries"])==1 and report["entries"][0]["status"]=="complete"
assert P(report["entries"][0]["path"]).resolve()==work/"vectors.lsrk"
assert report["test_report_version"]==2 and not report["entry_errors"]
counts["laser_test"]=report["passed"]
evidence["arms"]=report["arms"]
if mode=="replay": sys.exit()
for i,(old,new) in enumerate(c.seeds):
    assert old in body()
    mutant=P(c.name+".lsrk").read_text()
    assert old in mutant
    replay(getattr(c, "replay_prefix", c.prefix)(read)+"\n"+mutant.replace(old,new,1)+"\n"+recorded(),"fault"+str(i),True)
counts["refused_mutations"]=len(c.seeds)
if hasattr(c,"stock"): c.stock(globals(),libs)
else: tests(package,cargo("test",[package],"--lib"))
if P("oracle/adapter/lib.rs").exists(): integrate(libs)
if hasattr(c,"supplement"): c.supplement(globals())
controls()
counts["rust_passed"]=sum(t["passed"] for t in evidence["tests"].values())
counts["rust_ignored"]=sum(t["ignored"] for t in evidence["tests"].values())
(work/"evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
print(counts)
