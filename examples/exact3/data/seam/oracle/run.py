import hashlib, json, os, platform, re, shlex, subprocess, sys
from pathlib import Path

d = Path(os.environ["TMPDIR"])
stock = d/"stock"
laser = os.environ["LASER"]
pin = (Path(os.environ["KPORT"])/"compiler-pin").read_text().strip()
assert pin=="dc92ac9bdf9c69cb80b57c2959c232341494323a"
bench = sys.argv[1:] == ["bench"]
evidence = Path("evidence.json")
if not bench:
    evidence.unlink(missing_ok=True)
log = []
def run(*args, bad=False):
    cmd = list(map(str,args))
    log.append(shlex.join(cmd).replace(str(d),"$TMPDIR").replace(laser,"$LASER"))
    p = subprocess.run(cmd, text=True, capture_output=True)
    if (p.returncode != 0) != bad:
        print(log[-1],p.stdout[-1800:],p.stderr[-1800:])
        raise SystemExit(1)
    return p.stdout

def rust(name, *extra):
    run("rustc","--edition=2021","-O","-Clto=thin","-Ccodegen-units=1","-Cpanic=abort","-L",f"dependency={target}/deps",
        "--extern",f"exact_data_seam={target}/libexact_data_seam.rlib",
        "--extern","serde_json="+artifacts["serde_json"],
        "--extern","exact_plan="+artifacts["exact_plan"],
        f"oracle/{name}.rs","-o",d/name,*extra)

reference = run("bash","oracle/stock.sh")
counts = [int(x) for x in re.findall(r"test result: ok. (\d+) passed",reference)]
assert counts[:5] == [5,60,2,31,28] and sum(counts)==127,counts
print("Reference",counts)
target = Path(os.environ["CARGO_TARGET_DIR"])/"release"
messages=run("cargo","build","--message-format=json","--offline","--locked","--manifest-path",stock/"Cargo.toml","--release","-p","exact-data-seam")
artifacts={j["target"]["name"]:j["filenames"][0] for j in map(json.loads,messages.splitlines())
           if j.get("reason")=="compiler-artifact" and j["profile"]["opt_level"]=="3"}
order = Path("order").read_text().split()
files = {name: re.sub(r"(?m)^from .* import .*","",Path(name+".lsrk").read_text()) for name in order}
source = "\n".join(files.values())
lib = d/"seam.lsrk"
lib.write_text(source)
run(laser,"build",lib,"--release","--lean","--emit-abi",d/"abi","--static-lib",d/"libseam.a")
if bench:
    rust("bench","-L",d,"-lstatic=seam")
    subprocess.run(["/usr/bin/time","-l",d/"bench"],check=True)
    sys.exit()
proof = {}
for target_name in ("native64","wasm32"):
    j=json.loads(run(laser,"verify",lib,"--lean","--target="+target_name,"--json"))
    assert j["ok"] and j["lean_certify_ok"]
    a,t=j["lean_approved_sites"],j["lean_total_sites"]
    proof[target_name]=dict(approved=a,residual=t-a,functions=j["total_fns"])
print("Lean",proof)
sys.path.insert(0,"oracle")
import fixture
fixture.prepare(d)
rust("vectors")
vectors=run(d/"vectors")
Path("oracle/vectors.txt").write_text(vectors)
native_lines=[x for x in vectors.splitlines() if x.startswith(("seam_test_declared(", "seam_test_projection(", "seam_test_pointer("))]
lines=[x for x in vectors.splitlines() if x not in native_lines]
source+="\n"+Path("oracle/tests.lsrk").read_text()
def render(lines):
    tests=[]
    for i in range(0,len(lines),12):
        body="".join(f"\tif not ({x}): return false\n" for x in lines[i:i+12])
        tests.append(f"\npub fn test_seam_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar buf: FixedArray[u8,1024]=fixed_new()\n{body}\treturn true\n")
    return "".join(tests)
tests=render(lines)
replay=d/"replay.lsrk"
replay.write_text(source+tests)
native_files={name:Path(name+".lsrk").read_text() for name in Path("order-native").read_text().split()}
native_source="\n".join(files.values())+"\n"+"\n".join(native_files.values())
host=d/"host.lsrk"
host.write_text(native_source)
native_replay=d/"native_replay.lsrk"
native_replay.write_text(native_source+"\n"+Path("oracle/native.lsrk").read_text()+render(native_lines))
result=json.loads(run(laser,"test",replay,"--json"))
assert result["ok"] and result["passed"]==tests.count("pub fn test_") and len(result["arms"])==3
print("Replay",len(lines),result)
wasm=d/"replay.wasm"
run(laser,"build",replay,"--release","--lean","--target=wasm32","-o",wasm)
n=int(run("node","oracle/wasm.js",wasm))
assert n==tests.count("pub fn test_")
j=json.loads(run(laser,"verify",host,"--lean","--target=native64","--json"))
assert j["ok"] and j["lean_certify_ok"]
proof["hosted"]=dict(approved=j["lean_approved_sites"],residual=j["lean_total_sites"]-j["lean_approved_sites"],functions=j["total_fns"])
hosted=json.loads(run(laser,"test",native_replay,"--target=native64","--json"))
assert hosted["ok"] and hosted["passed"]==render(native_lines).count("pub fn test_")+2 and len(hosted["arms"])==3
print("Hosted",len(native_lines),hosted)
(d/"native").mkdir(exist_ok=True)
native_lib=d/"native/seam.lsrk"
native_lib.write_text(native_source)
run(laser,"build",native_lib,"--target=native64","--release","--lean","--emit-abi",d/"abi","--static-lib",d/"libseam.a")
bindings=run("python3","oracle/adapter/install.py").splitlines()
integrated=run("cargo","test","--offline","--locked","--manifest-path",d/"integrated/Cargo.toml","-p","exact-data-seam","-p","exact-logic-abi")
integrated_counts=[int(x) for x in re.findall(r"test result: ok. (\d+) passed",integrated)]
assert integrated_counts==[60,2,31,1,0],integrated_counts
print("Integration",len(bindings),integrated_counts)
import mutate
refused=mutate.check(d,files,lines,render,run,laser,native_files,native_lines)
print("Mutations refused",len(refused))
data=dict(exact3="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
    compiler=pin,
    binary_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
    host=platform.platform(),reference=counts,commands=log,
    k_sha256=hashlib.sha256(source.encode()).hexdigest(),
    hosted_sha256=hashlib.sha256(native_source.encode()).hexdigest(),
    rung3=dict(scope="Selected bodies only",replacements=bindings,counts=integrated_counts),rung1=proof,rung2=dict(hosted=hosted,native_vectors=len(native_lines),vectors=len(lines),tests=tests.count("pub fn test_"),arms=result["arms"],wasm=n,refused=refused))
evidence.write_text(json.dumps(data,indent=2)+"\n")
