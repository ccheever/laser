"""Rebuild one crate from its pinned Rust oracle and ordered K sources."""
import shutil, csv, hashlib, json, os, platform, re, subprocess, sys, tempfile
from pathlib import Path

here = Path.cwd()
crate = here.name
prefix = dict(clips="gcx", scene="gs", bench="gb")[crate]
root = Path(os.environ["RUST_TREE"]).resolve()
game = root / "game"
out = Path(tempfile.mkdtemp(prefix=crate+"-", dir=os.environ["TMPDIR"]))
print(out, flush=True)
laser = os.environ["LASER"]
package = "exact-game-" + crate
native = Path(os.environ["CARGO_TARGET_DIR"]) / "release"
bench = sys.argv[1:] == ["bench"]
commands = []
def run(*args, cwd=out, allow=False):
    args = list(map(str,args))
    result = subprocess.run(args, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    log = out / f"command-{len(commands)}.log"
    log.write_text(result.stdout)
    command = " ".join(args).replace(str(out),"$OUT").replace(str(root),"$RUST_TREE").replace(laser,"laser").replace(str(here),".").replace(str(native.parent),"$CARGO_TARGET_DIR")
    commands.append(dict(command=command,code=result.returncode))
    if result.returncode and not allow:
        print(command, result.stdout[-3000:])
        raise SystemExit(result.returncode)
    return result

def digest(b):
    return hashlib.sha256(b).hexdigest()

def rustc(source, output, *extra):
    args = ["rustc","--edition=2021","-O","-C","overflow-checks=yes",*libs]
    for name in [crate,"core","asset","clips_indexed"]:
        lib = "exact_game_"+name
        args.extend(["--extern",f"{lib}={native}/lib{lib}.rlib"])
    run(*args,here/"oracle"/source,"-o",out/output,*extra,cwd=game)

def results(log):
    counts = re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;',log)
    assert counts
    return dict(zip(("passed","failed","ignored"), map(lambda x:sum(map(int,x)),zip(*counts))))

build = run("cargo","build","--offline","--locked","--release","--message-format=json","-p",package,"-p","exact-game-core","-p","exact-game-asset","-p","exact-game-clips-indexed",cwd=game)
dirs = {Path(f).parent for line in build.stdout.splitlines() if line.startswith("{")
        for f in json.loads(line).get("filenames",[])}
libs = ["-Ldependency="+str(d) for d in sorted(dirs)]
source = "\n".join((here/name).read_text() for name in (here/"modules").read_text().split())
names=re.findall(r"^(?:pub )?(?:fn|const|record|sum|owner) +([A-Za-z_][A-Za-z_0-9]*)",source,re.M)
assert len(names)==len(set(names)), "duplicate name in joined K"
k = out / (prefix+".lsrk")
k.write_text(source)
run(laser,"build",k,"--release","--lean","--target=native64","--emit-abi","abi")
run("clang","-O3","-std=c11","-ffp-contract=off","-c",f"abi/{prefix}.c","-o","native.o")
run("llvm-ar" if shutil.which("llvm-ar") else "ar","rcsD",f"lib{prefix}.a","native.o")
os.environ["LANE_ABI"] = str(out/"abi"/(prefix+".rs"))
if bench:
    rustc("bench.rs","measure","-C","link-arg="+str(out/"native.o"))
    timer=["-l"] if platform.system()=="Darwin" else ["-f","%M maximum resident set size"]
    pairs = ["pair,engine,ns,checksum,max_rss_bytes"]
    for i in range(6):
        checks = []
        for engine in (["K","Rust"] if i%2 else ["Rust","K"]):
            sample=run("time",*timer,out/"measure",engine).stdout
            ns, checksum = sample.splitlines()[0].split()
            rss = re.search(r"(\d+)\s+maximum resident set size",sample)[1]
            if timer[0]!="-l": rss=int(rss)*1024
            pairs.append(f"{i},{engine},{ns},{checksum},{rss}")
            checks.append(checksum)
        assert checks[0] == checks[1]
    print("\n".join(pairs))
    (here/"oracle/bench.csv").write_text("\n".join(pairs)+"\n")
    sys.exit()

evidence = dict(crate=package,exact3_pin="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
    compiler_pin=os.environ.get("K_PIN","dc92ac9bdf9c69cb80b57c2959c232341494323a"),
    compiler_sha256=digest(Path(shutil.which(laser) or laser).read_bytes()),
    host=[platform.platform(),run("rustc","--version",cwd=game).stdout.strip()],
    source_sha256=digest(k.read_bytes()),rungs={},commands=commands)
lean = {}
for target in ("native64","wasm32"):
    j=json.loads(run(laser,"verify",k,"--lean","--target="+target,"--json").stdout)
    assert j["ok"] and j["verification_mode"]=="lean4" and j["lean_certify_ok"]
    lean[target] = dict(approved=j["lean_approved_sites"],residual=j["lean_total_sites"]-j["lean_approved_sites"])
run(laser,"build",k,"--lean","--release","--target=wasm32","-o","library.wasm")
evidence["rungs"][1]=lean
# Harvest the original key builders before the private reader comparison.
key_forms=(game/"clips/tests/common/key_forms.rs").read_text()
body=key_forms[key_forms.index("    for kind in ["):key_forms.index("            for count in 1..=3")]
(out/"key_forms.rs").write_text("fn key_forms(){let mut data=Vec::new();let mut n=0;\n"+body+
    "record_curves(&mut data,kind,&channels); n+=1;}}emit(\"curves\",&data,n*8*3);}")
os.environ["KEY_FORMS"]=str(out/"key_forms.rs")
exec((here/"oracle/example.py").read_text())
original=game/crate/"src/refusal.rs"
(out/"original.rs").write_text('#[path = '+json.dumps(str(original))+'] mod original;')
os.environ["REFUSAL_SOURCE"]=str(out/"original.rs")
rustc("vectors.rs","record","--cfg","exact_clips_delivery_refusals")
os.environ["FULL_STREAM"]=str(out/"full.bin")
vectors = run(out/"record",cwd=game).stdout
rustc("full.rs","full","-C","link-arg="+str(out/"native.o"))
answer,words=run(out/"full").stdout.split()
run("node",here/"oracle/full.mjs")
evidence["sample_table"]=dict(words=int(words),digest=answer,native=True,wasm=True,sha256=digest((out/"full.bin").read_bytes()))
(out/"vectors.txt").write_text(vectors)
if (here/"oracle/vectors.txt").read_bytes()!=vectors.encode():
    raise SystemExit("Rust answers differ from the committed oracle. Inspect "+str(out/"vectors.txt"))
tests = source+"\n"+(here/"oracle/replay.lsrk").read_text()
counts = {}
for row in vectors.splitlines():
    tag,n,encoded = row.split()
    assert tag not in counts
    counts[tag]=int(n)
    blob = "".join(f"\\x{x:02x}" for x in bytes.fromhex(encoded))
    tests += f'\n@export_abi\npub fn test_{prefix}_{tag}() -> bool:\n\treturn {prefix}_replay_{tag}(b"{blob}")\n'
suite = out/"suite.lsrk"
suite.write_text(tests)
test = run(laser,"test",suite,"--target=native64").stdout
print(test[-500:],flush=True)
assert f"{len(counts)}/{len(counts)} passed" in test
run(laser,"build",suite,"--lean","--release","--target=wasm32","-o","suite.wasm")
run("node",here/"oracle/wasm.mjs",*[f"laser_test_{prefix}_{name}" for name in counts])
mutants = []
for entry in (here/"oracle/mutations.tsv").read_text().splitlines():
    name,old,new = entry.split("\t")
    assert source.count(old)==1,old
    path = out/(name+".lsrk")
    path.write_text(tests.replace(old,new,1))
    trial=run(laser,"test",path,"--target=native64",allow=True)
    if not trial.returncode or "FAIL test_"+prefix not in trial.stdout:
        sys.exit(f"surviving or invalid mutation {name}: {trial.stdout[-800:]}")
    mutants.append(name)
evidence["rungs"][2]=dict(vectors=counts,sha256=digest(vectors.encode()),three_arm=len(counts),wasm=len(counts),mutations_rejected=mutants)
evidence["rungs"][3]=dict(claimed=False, reason="The adapter still links unported bodies.")
stock=run("cargo","test","--locked","--offline","-p",package,cwd=game,allow=True)
evidence["stock"]=results(stock.stdout)
if stock.returncode: evidence["stock"]["output"]=re.sub(r"\(\d{6,}\) panicked","(thread) panicked",stock.stdout[-1800:])
if (here/"oracle/adapter/run.py").exists():
    exec((here/"oracle/adapter/run.py").read_text())
print(evidence["stock"], lean, counts, mutants)
(here/"evidence.json").write_text(json.dumps(evidence,indent=2).replace(str(out),"$OUT").replace(str(root),"$RUST_TREE").replace(str(here),".")+"\n")
rows=list(csv.DictReader((here/"coverage.csv").open()))
actual={str(path.relative_to(root)) for sub in ["src","tests","examples"] for path in (game/crate/sub).rglob("*.rs")}
assert len(rows)==len(actual) and {r["rust_path"] for r in rows}==actual
for row in rows:
    assert int(row["rung"])<=2
    for file in row["k_paths"].split(): assert (here/file).is_file()
sys.exit(stock.returncode or evidence.get("adapter_code",0))
