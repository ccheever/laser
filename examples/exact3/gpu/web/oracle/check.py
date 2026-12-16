package='exact-gpu-web'
subdir='web'
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys, tempfile
from pathlib import Path

mode = sys.argv[1:]
laser = os.environ["LASER"]
target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
work = target / ("port-" + package)
work.mkdir(parents=True, exist_ok=True)
tmp = tempfile.TemporaryDirectory(dir=work)
job = Path(tmp.name)
os.environ["TMPDIR"] = tmp.name
src = job / "port.lsrk"
abi = job / "abi"
report = {"host": platform.platform(), "package": package}
section = report["tools"] = {}
paths = {str(job): "$JOB", str(target): "$CARGO_TARGET_DIR", laser: "$LASER"}

def run(*args, reject=False):
    cmd = shlex.join(list(map(str, args)))
    for path, label in paths.items():
        cmd = cmd.replace(path, label)
    section.setdefault("commands", []).append(cmd)
    print(cmd, file=sys.stderr, flush=True)
    p = subprocess.run(args, text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    if bool(p.returncode) != reject:
        print(p.stderr, file=sys.stderr)
        raise RuntimeError(p.stdout[-2000:] + p.stderr[-2000:])
    return p.stdout

def sha(s):
    return hashlib.sha256(s).hexdigest()

for line in Path("oracle/vendor.sha256").read_text().splitlines():
    digest, name = line.split()
    assert sha(Path(name).read_bytes()) == digest, name
base = next((p/"base" for p in Path.cwd().parents if p.name=="exact3"), None)
for f in Path("vendor/base").glob("*.lsrk"):
    if base and base.is_dir():
        assert (base/"snapshot/007"/f.name).read_bytes()==f.read_bytes()
    print(f, "007", file=sys.stderr)
raw = "".join(Path(f).read_text()+"\n" for f in Path("order").read_text().splitlines())
src.write_text(raw)
report["source_sha256"] = sha(raw.encode())

def committed():
    return oracle_text()+Path("oracle/private.lsrk").read_text()

def oracle_text():
    return Path("oracle/requests.lsrk").read_text()+Path("oracle/vectors.lsrk").read_text()

def build():
    run(laser,"build",src,"--target=native64","--release","--lean","--emit-abi",abi,"--static-lib",abi/"libport.a")

if mode==["build"]:
    src = work/"port.lsrk"
    src.write_text(raw)
    abi = work/"abi"
    build()
    sys.exit()
if mode==["replay"]:
    cases=committed()
    names=re.findall(r"^pub fn (test_\w+)\(",cases,re.M)
    assert names
    src.write_text(raw+cases+"\npub fn replay() -> u32:\n"+"".join(f"\tif not {n}(): return {i}\n" for i,n in enumerate(names,1))+"\treturn 0\n")
    baseline=int(run(laser,"run",src,"--entry","replay"))
    assert baseline==0,names[baseline-1]
    sys.exit()

rust = Path(os.environ["RUST_TREE"]).resolve()
paths[str(rust)]="$RUST_TREE"
workspace=job/"gpu"
shutil.copytree(rust/"gpu",workspace,symlinks=True,ignore=shutil.ignore_patterns("target"))
crate=workspace/subdir
cargo=["--offline","--locked","--manifest-path",crate/"Cargo.toml"]
os.environ.update(K_ABI=str(abi))
report["rust_pin"]=run("git","-C",rust,"rev-parse","HEAD").strip() if (rust/".git").exists() else os.environ["EXACT3_PIN"]
report["rustc"]=run("rustc","--version").strip()
report["compiler_pin"]=re.search(r"git=(\w+)",run(laser,"--version"))[1]
assert report["rustc"].startswith("rustc 1.100.1 ")
assert report["rust_pin"]=="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f"
def example(name):
    dest=crate/"fixture/examples"/(name+".rs")
    if name=="vectors":
        dest.parent.mkdir(exist_ok=True)
        shutil.copyfile("oracle/browser.rs",dest.parent/"browser.in")
        methods=(crate/"src/browser.rs").read_text()
        methods=re.sub(r"(?m)^\s*(?:#\[wasm_bindgen[^\n]*|use wasm_bindgen::.*|use exact_gpu_wgpu::.*)$","",methods)
        (dest.parent/"methods.in").write_text(methods)
    dest.parent.mkdir(exist_ok=True)
    shutil.copyfile("oracle/"+name+".rs",dest)
    return run("cargo","run","--quiet",*cargo,"-p","exact-gpu-web-fixture","--example",name)

def differential():
    global section
    section=report["rung2"]={}
    vectors=example("vectors")
    frozen=Path("oracle/vectors.lsrk")
    if mode==["record"]:
        i=vectors.index("const reply_bytes:")
        Path("oracle/requests.lsrk").write_text(vectors[:i])
        frozen.write_text(vectors[i:])
        sys.exit()
    assert vectors==oracle_text(), "oracle changed"
    section["oracle_sha256"]=sha(vectors.encode())
    vectors=committed()
    tests=job/"tests.lsrk"
    tests.write_text(raw+vectors)
    verdict=json.loads(run(laser,"test",tests,"--json","--native-timeout-ms","3600000"))
    assert verdict["ok"] and verdict["passed"]==vectors.count("pub fn test_")>0
    assert set(verdict["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    assert [(x["path"],x["status"]) for x in verdict["entries"]]==[(str(tests),"complete")]
    section.update(tests=verdict["passed"],arms=verdict["arms"])
    section=report["rung1"]={}
    proof=json.loads(run(laser,"verify",src,"--target=native64","--lean","--json"))
    assert proof["ok"] and proof["lean_certify_ok"]
    n=proof["lean_approved_sites"]
    section.update(approved=n,residual=proof["lean_total_sites"]-n)
    build()
    wasm_build(tests,verdict)

def wasm_build(tests=None,verdict=None):
    global section
    section=report["wasm32"]={}
    wasm=job/"port.wasm"
    host=re.search(r"(?m)^host: (.+)$",run("rustc","-vV"))[1]
    linker=shutil.which("wasm-ld") or Path(run("rustc","--print","sysroot").strip())/"lib/rustlib"/host/"bin/rust-lld"
    for tool in ("wasm-ld","wasm-ld-"+run("clang","-dumpversion").split(".")[0]):
        (job/tool).symlink_to(linker)
    os.environ["PATH"]=str(job)+os.pathsep+os.environ["PATH"]
    os.environ["PORT_CLANG"]=os.environ.get("LASER_WASM_CC","clang")
    os.environ["LASER_WASM_CC"]=str(Path("oracle/wasmcc.py").resolve())
    os.environ["K_WASM_C"]=str(job/"port.c")
    run(laser,"build",tests or src,"--target=wasm32","--lean","--release","--wasm-ld-arg=-zstack-size=4194304","-o",wasm)
    # Compile that translation unit for Rust's final wasm link.
    run(os.environ["PORT_CLANG"],"--target=wasm32","-ffreestanding","-fno-strict-aliasing","-ffp-contract=off","-fno-fast-math","-DLASER_FREESTANDING","-ffunction-sections","-fdata-sections","-O3","-c",job/"port.c","-o",job/"port.o")
    if tests is None: return
    count=int(run("node","oracle/wasm.js",wasm).split()[-1])
    assert count==verdict["passed"]
    section.update(passed=count)

def link_wasm():
    output=job/"port.o"
    run("cargo","rustc",*cargo,"--lib","--target","wasm32-unknown-unknown","--","-Clink-arg="+str(output))
    return target/"wasm32-unknown-unknown/debug"/(package.replace("-","_")+".wasm")

def client(name):
    output=package.replace("-","_")+"_"+name
    dest=crate/"examples"/(output+".rs")
    dest.parent.mkdir(exist_ok=True)
    shutil.copyfile("oracle/"+name+".rs",dest)
    profile=["--release"] if name=="bench" else []
    run("cargo","rustc",*cargo,*profile,"--example",output,"--","-Copt-level=3","-Lnative="+str(abi),"-lstatic=port")
    return target/("release" if profile else "debug")/"examples"/output

def benchmark():
    build()
    binary=client("bench")
    with (job/"samples").open("w") as out:
        proc=subprocess.Popen([binary],stdout=out)
        _,status,usage=os.wait4(proc.pid,0)
        proc.returncode=os.waitstatus_to_exitcode(status)
        assert proc.returncode==0
    rss=usage.ru_maxrss//(1024 if sys.platform=="darwin" else 1)
    data="workload,iterations,pair,rust_ns,k_ns\n"+(job/"samples").read_text()+f"peak_RSS_KiB,{rss}\n"
    print(data)
    Path("oracle/bench.csv").write_text(data)

def generated():
    count=int(run(client("generate")))
    assert count>=1000000
    report["rung2"]["generated_per_entry"]=count

def faults():
    global section
    section=report["mutations"]={}
    cases=committed()
    names=re.findall(r"^pub fn (test_\w+)\(",cases,re.M)
    harness=cases+"\npub fn replay() -> u32:\n"+"".join(f"\tif not {n}(): return {i}\n" for i,n in enumerate(names,1))+"\treturn 0\n"
    test=job/"fault.lsrk"
    test.write_text(raw+harness)
    baseline=int(run(laser,"run",test,"--entry","replay"))
    assert baseline==0,names[baseline-1]
    rejected=[]
    for line in Path("oracle/mutations.tsv").read_text().splitlines():
        old,new=line.split("\t")
        assert raw.count(old)==1,old
        test.write_text(raw.replace(old,new)+harness)
        result=int(run(laser,"run",test,"--entry","replay"))
        assert 1<=result<=len(names),line
        rejected.append([old,new,names[result-1]])
    section["rejected"]=rejected
    log=Path("oracle/kmutate.tsv").read_text().splitlines()[1:]
    assert log and all(line.split("\t")[5] in ("refused","SURVIVED") for line in log)
    section["sweep"]={"commands":["kmutate "+name+" --root . --seed 17 --run './check.sh replay'" for name in sorted({row.split("\t")[0] for row in log})],
                      "sampled":len(log),"initial_survivors":sum("\tSURVIVED\t" in line for line in log),
                      "log_sha256":sha(Path("oracle/kmutate.tsv").read_bytes())}

if mode==["bench"]:
    benchmark()
    sys.exit()
if mode==["generate"]:
    build()
    report["rung2"]={}
    generated()
    sys.exit()
if mode==["mutations"]:
    faults()
    sys.exit()

exec(Path("oracle/integrate.py").read_text())
if mode==["adapter"]:
    build()
    wasm_build()
    integrate()
else:
    differential()
    generated()
    integrate()
    faults()
    Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
