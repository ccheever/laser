import hashlib, json, os, platform, re, shlex, subprocess, sys
from pathlib import Path

d = Path(os.environ["TMPDIR"])
stock = d/"stock"
laser = os.environ["LASER"]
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
        f"oracle/{name}.rs","-o",d/name,*extra)

reference = run("bash","oracle/stock.sh")
counts = [int(x) for x in re.findall(r"test result: ok. (\d+) passed",reference)]
assert counts[:4] == [5,60,2,28] and sum(counts)==96,counts
print("Reference",counts)
target = Path(os.environ["CARGO_TARGET_DIR"])/"release"
run("cargo","build","--offline","--locked","--manifest-path",stock/"Cargo.toml","--release","-p","exact-data-seam")
order = Path("order").read_text().split()
files = {name: Path(name+".lsrk").read_text() for name in order}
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
    proof[target_name]=dict(approved=a,residual=t-a,functions=j["verified_fns"])
print("Lean",proof)
rust("vectors")
vectors=run(d/"vectors")
Path("oracle/vectors.txt").write_text(vectors)
lines=vectors.splitlines()
tests=[]
for i in range(0,len(lines),12):
    body="".join(f"\tif not ({x}): return false\n" for x in lines[i:i+12])
    tests.append(f"\npub fn test_seam_{i}() -> bool:\n\tfacets no_gc, fuel\n{body}\treturn true\n")
replay=d/"replay.lsrk"
replay.write_text(source+"".join(tests))
result=json.loads(run(laser,"test",replay,"--json"))
assert result["ok"] and result["passed"]==len(tests) and len(result["arms"])==3
print("Replay",len(lines),result)
wasm=d/"replay.wasm"
run(laser,"build",replay,"--release","--lean","--target=wasm32","-o",wasm)
n=int(run("node","oracle/wasm.js",wasm))
assert n==len(tests)
refused=[]
for i,line in enumerate(Path("oracle/mutations.tsv").read_text().splitlines()):
    key,before,after=line.split("\t")
    assert files[key].count(before)==1,before
    mutant=d/f"mutant{i}.lsrk"
    mutant.write_text("\n".join(v.replace(before,after) if k==key else v for k,v in files.items())+"".join(tests))
    j=json.loads(run(laser,"test",mutant,"--json",bad=True))
    assert j["failed"]>0 and j["arms"]==result["arms"]
    refused.append([key,before,j["failed"]])
print("Mutations refused",len(refused))
data=dict(exact3="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
    compiler="dc92ac9bdf9c69cb80b57c2959c232341494323a",
    binary_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
    host=platform.platform(),reference=counts,commands=log,
    k_sha256=hashlib.sha256(source.encode()).hexdigest(),
    rung1=proof,rung2=dict(vectors=len(lines),tests=len(tests),arms=result["arms"],wasm=n,refused=refused))
evidence.write_text(json.dumps(data,indent=2)+"\n")
