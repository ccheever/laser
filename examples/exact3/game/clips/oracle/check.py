from source import joined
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
run(laser,"check",here/"space.lsrk")
run(laser,"check",here/"walk.lsrk")
source=joined(here, "modules")
names=re.findall(r"^(?:pub )?(?:fn|const|record|sum|owner) +([A-Za-z_][A-Za-z_0-9]*)",source,re.M)
assert len(names)==len(set(names)), "duplicate name in joined K"
k = out / (prefix+".lsrk")
k.write_text(source)
run(laser,"build",k,"--release","--lean","--target=native64","--emit-abi","abi")
run(os.environ.get("CC","clang"),"-O3","-std=c11","-ffp-contract=off","-c",f"abi/{prefix}.c","-o","native.o")
run(os.environ.get("AR","ar"),"rcs",f"lib{prefix}.a","native.o")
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
    (out/"bench.csv").write_text("\n".join(pairs)+"\n")
    sys.exit()

def revision(value):
    value=value.strip()
    if not re.fullmatch(r"[a-f0-9]{40}",value):
        raise ValueError("Expected a full git revision")
    return value

compiler_pin=revision(os.environ["K_PIN"])
reference=revision(run("git","rev-parse","HEAD",cwd=root).stdout if (root/".git").exists() else os.environ["EXACT3_PIN"])
evidence = dict(crate=package,exact3_pin=reference,
    compiler_pin=compiler_pin,
    compiler_sha256=digest(Path(shutil.which(laser) or laser).read_bytes()),
    host=[platform.platform(),run("rustc","--version",cwd=game).stdout.strip()],
    source_sha256=digest(k.read_bytes()),rungs={},commands=commands)
from samples import verify
evidence["samples"]=verify()
lean = {}
for target in ("native64","wasm32"):
    j=json.loads(run(laser,"verify",k,"--lean","--target="+target,"--json").stdout)
    assert j["ok"] and j["verification_mode"]=="lean4" and j["lean_certify_ok"]
    lean[target] = dict(approved=j["lean_approved_sites"],residual=j["lean_total_sites"]-j["lean_approved_sites"])
run(laser,"build",k,"--lean","--release","--target=wasm32","--wasm-ld-arg","-z","--wasm-ld-arg","stack-size=1048576","-o","library.wasm")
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
# Keep the private macro and its four arithmetic helpers byte-for-byte.
clip_source=(game/crate/"src/clip.rs").read_text()
parts=[]
for function in ("power","eval","dot","mix"):
    start=clip_source.index("fn "+function+"(")
    parts.append(clip_source[start:clip_source.index("\n}",start)+2])
(out/"segment.rs").write_text("\n".join(parts))
os.environ["SEGMENT_HELPERS"]=str(out/"segment.rs")
macro=(game/crate/"src/interpolation.rs").read_text()
(out/"interpolation.rs").write_text(macro[macro.index("macro_rules!"):])
os.environ["INTERPOLATION"]=str(out/"interpolation.rs")
exec((here/"oracle/measure.py").read_text())
rustc("generated.rs","generated","-C","link-arg="+str(out/"native.o"))
total,springs,comparisons,drafts,valid,dirs,spaces,packed=map(int,run(out/"generated").stdout.split())
assert total>=1_000_000 and comparisons>0
tag,n,cases=run("node",here/"oracle/packed.mjs",out/"library.wasm").stdout.split()
assert tag=="packed_large" and int(cases)==packed and packed>0
evidence["packed_abi"]=dict(keys=int(n),native=packed,wasm=int(cases))
evidence["resident"]=dict(seed="faced123",drafts=drafts,accepted=valid,directories=dirs,spaces=spaces)
evidence["float_edges"]=dict(seed="f17e5eed",comparisons=comparisons)
evidence["spring_wire"]=dict(seed="6d2b79f5",inputs=total,accepted=springs)
motion=(game/crate/"src/motion.rs").read_text()
parts=[]
for function in ("series","turned","fract"):
    start=motion.index("fn "+function+"(")
    parts.append(motion[start:motion.index("\n}",start)+2])
(out/"motion_helpers.rs").write_text("\n".join(parts))
os.environ["MOTION_HELPERS"]=str(out/"motion_helpers.rs")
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
declarations=re.findall(r"^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)",tests,re.M)
assert len(declarations)==len(set(declarations)), "duplicate declaration in replay"
suite.write_text(tests)
test = run(laser,"test",suite,"--target=native64").stdout
print(test[-500:],flush=True)
assert f"{len(counts)}/{len(counts)} passed" in test
run(laser,"build",suite,"--lean","--release","--target=wasm32","--wasm-ld-arg","-z","--wasm-ld-arg","stack-size=1048576","-o","suite.wasm")
run("node",here/"oracle/wasm.mjs",*[f"laser_test_{prefix}_{name}" for name in counts])
# Fail at the first wrong answer. Compiler rejection alone is never a
# witness. A trap or inconclusive run needs the normal three-arm test.
from concurrent.futures import ThreadPoolExecutor
groups=["test_"+prefix+"_"+tag for tag in counts]
driver="\n@export_abi\npub fn first_failure() -> u32:\n\tfacets fuel\n"
for i,group in enumerate(groups,1):
    driver+=f"\tif not {group}(): return {i}\n"
driver+="\treturn 0\n"
control=out/"unchanged.lsrk"
control.write_text(tests+driver)
assert run(laser,"run",control,"--entry","first_failure").stdout.strip()=="0"

def try_mutant(entry):
    name,old,new=entry.split("\t")
    assert source.count(old)==1,old
    path=out/(name+".lsrk")
    path.write_text(tests.replace(old,new,1)+driver)
    trials=[]
    def trial(*args):
        result=subprocess.run([laser,*args],cwd=out,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        trials.append(("laser "+" ".join(map(str,args)),result))
        return result
    first=trial("run",path,"--entry","first_failure")
    answer=first.stdout.strip()
    if not first.returncode and answer.isdecimal() and 1<=int(answer)<=len(groups):
        return name,trials,groups[int(answer)-1]
    full=trial("test",path,"--target=native64")
    failure=re.search(r"FAIL (test_"+prefix+r"_\w+)",full.stdout)
    if full.returncode!=1 or not failure or failure[1] not in groups:
        raise RuntimeError(f"surviving or invalid mutation {name}: {full.stdout[-800:]}")
    return name,trials,failure[1]

mutants=[]
witnesses={}
entries=(here/"oracle/mutations.tsv").read_text().splitlines()
if not entries: raise RuntimeError("empty mutation manifest")
with ThreadPoolExecutor(max_workers=2) as pool:
    for name,trials,group in pool.map(try_mutant,entries):
        for command,trial in trials:
            (out/f"command-{len(commands)}.log").write_text(trial.stdout)
            commands.append(dict(command=command.replace(str(out),"$OUT"),code=trial.returncode))
        assert name not in witnesses
        witnesses[name]=dict(group=group,stage="run" if len(trials)==1 else "test")
        mutants.append(name)
evidence["mutation_witnesses"]=witnesses
evidence["rungs"][2]=dict(vectors=counts,sha256=digest(vectors.encode()),three_arm=len(counts),wasm=len(counts),mutations_rejected=mutants)
exec((here/"oracle/indexed.py").read_text())
evidence["rungs"][3]=dict(claimed=False, reason="The adapter still links unported bodies.")
from controls import suite_record, compare_suites, verify_comparator
def cargo_suite(name,tree):
    trial=run("cargo","test","--no-fail-fast","--locked","--offline","-p",name,cwd=tree,allow=True)
    record=suite_record(trial)
    print(name,trial.returncode,record["passed"],"passed",record["failures"],flush=True)
    return record
if (here/"oracle/adapter/run.py").exists():
    exec((here/"oracle/adapter/run.py").read_text())
# The required pair must pass outright. Supplemental suites must match stock.
guide="exact-game-guide"
integration=evidence["adapter"]
pair=(evidence["stock"],integration[package],integration[guide])
passed=evidence["comparison"]["passed"] and all(r.get("passed",0)>0 and r.get("failed")==0 and "output" not in r for r in pair)
owners={
    "game/clips/src/interpolation.rs":"Both named and callback readers call gcx_interpolate. The Rust macro is removed.",
    "game/clips/src/curves.rs":"The complete Rust module is replaced. K owns search requests, endpoint selection, weight checks and blending.",
    "game/clips/src/motion.rs":"Spring constructors, evaluation, error selection and retargeting run in K. Rust retains the generic Data derive and Fragment conversion.",
}
evidence["rungs"][3]=dict(claimed=passed,whole_crate=False,required=[package,guide],
    files=owners if passed else {},additional_failures=[n for n,r in integration.items() if "output" in r])
print(evidence["stock"], lean, counts, mutants)
(out/"evidence.json").write_text(json.dumps(evidence,indent=2).replace(str(out),"$OUT").replace(str(root),"$RUST_TREE").replace(str(here),".")+"\n")
rows=list(csv.DictReader((here/"coverage.csv").open()))
actual={str(path.relative_to(root)) for sub in ["src","tests","examples"] for path in (game/crate/sub).rglob("*.rs")}
assert len(rows)==len(actual) and {r["rust_path"] for r in rows}==actual
for row in rows:
    rung=int(row["rung"])
    assert rung<=2 or (rung==3 and row["rust_path"] in evidence["rungs"][3]["files"])
    assert int(row["rust_lines"])==(root/row["rust_path"]).read_bytes().count(b"\n"),row["rust_path"]
    assert row["kind"]!="test" or row["status"] in ("untouched","replayed")
    for file in row["k_paths"].split(): assert (here/file).is_file()
if not evidence["comparison"]["passed"]:
    sys.exit("adapter differs from stock: "+repr(evidence["comparison"]["changed"]))
