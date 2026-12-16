package='exact-gpu-ring-fixture'
subdir='ring/fixture'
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

def build():
    run(laser,"build",src,"--target=native64","--release","--lean","--emit-abi",abi,"--static-lib",abi/"libport.a")

if mode==["build"]:
    src = work/"port.lsrk"
    src.write_text(raw)
    abi = work/"abi"
    build()
    sys.exit()
if mode==["replay"]:
    cases=Path("oracle/vectors.lsrk").read_text()
    names=re.findall(r"^pub fn (test_\w+)\(",cases,re.M)
    assert names
    src.write_text(raw+cases+"\npub fn replay() -> u32:\n"+"".join(f"\tif not {n}(): return {i}\n" for i,n in enumerate(names,1))+"\treturn 0\n")
    assert run(laser,"run",src,"--entry","replay").strip()=="0"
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
    dest=crate/"examples"/(name+".rs")
    dest.parent.mkdir(exist_ok=True)
    shutil.copyfile("oracle/private.lsrk",dest.parent/"private.lsrk")
    shutil.copyfile("oracle/"+name+".rs",dest)
    return run("cargo","run","--quiet",*cargo,"--example",name)

def differential():
    global section
    section=report["rung2"]={}
    vectors=example("vectors")
    frozen=Path("oracle/vectors.lsrk")
    if mode==["record"]:
        frozen.write_text(vectors)
        sys.exit()
    assert vectors==frozen.read_text(), "oracle changed"
    section["oracle_sha256"]=sha(vectors.encode())
    tests=job/"tests.lsrk"
    tests.write_text(raw+vectors)
    verdict=json.loads(run(laser,"test",tests,"--json","--pilot-fuel","200000000","--native-timeout-ms","3600000"))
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
    section=report["wasm32"]={}
    wasm=job/"port.wasm"
    host=re.search(r"(?m)^host: (.+)$",run("rustc","-vV"))[1]
    linker=shutil.which("wasm-ld") or Path(run("rustc","--print","sysroot").strip())/"lib/rustlib"/host/"bin/rust-lld"
    for tool in ("wasm-ld","wasm-ld-"+run("clang","-dumpversion").split(".")[0]):
        (job/tool).symlink_to(linker)
    os.environ["PATH"]=str(job)+os.pathsep+os.environ["PATH"]
    run(laser,"build",tests,"--target=wasm32","--lean","--release","--wasm-ld-arg=-zstack-size=4194304","-o",wasm)
    count=int(run("node","oracle/wasm.js",wasm).split()[-1])
    assert count==verdict["passed"]
    section.update(passed=count)

differential()
Path("evidence.json").write_text(json.dumps(report,indent=2)+"\n")
