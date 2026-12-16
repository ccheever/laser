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
    for name in [crate,"core","lantern_field","physics_kinematic"]:
        lib = "exact_game_"+name
        args.extend(["--extern",f"{lib}={native}/lib{lib}.rlib"])
    run(*args,here/"oracle"/source,"-o",out/output,*extra,cwd=game)

def results(log):
    counts = re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;',log)
    assert counts
    return dict(zip(("passed","failed","ignored"), map(lambda x:sum(map(int,x)),zip(*counts))))

build = run("cargo","build","--offline","--locked","--release","--message-format=json","-p",package,"-p","exact-game-core","-p","exact-game-lantern-field","-p","exact-game-physics-kinematic",cwd=game)
dirs = {Path(f).parent for line in build.stdout.splitlines() if line.startswith("{")
        for f in json.loads(line).get("filenames",[])}
libs = ["-Ldependency="+str(d) for d in sorted(dirs)]
run(laser,"check",here/"layout.lsrk")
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
# Private leaf operations have no public entry. Copy them verbatim for probes.
leaves=[]
for file,name in [("spawn","is_path"),("tables","distance")]:
    code=(game/crate/"src"/(file+".rs")).read_text()
    a=code.index("fn "+name+"(")
    leaves.append(code[a:code.index("\n}",a)+2])
(out/"leaves.rs").write_text("\n".join(leaves))
os.environ["LEAVES"]=str(out/"leaves.rs")
# Execute the actual fixture construction from the crate's world-start test.
fixture=(game/crate/"tests/content_ceiling.rs").read_text()
definition=fixture[fixture.index("#[derive"):fixture.index("exact_game_core::authored!")]
body=fixture[fixture.index("    let row ="):fixture.index("    let source =")]
(out/"ceiling_fixture.rs").write_text(definition+"fn largest()->(Vec<u8>,usize) {\n"+body+"    (bytes,overhead)\n}")
os.environ["CEILING_FIXTURE"]=str(out/"ceiling_fixture.rs")
code=(game/crate/"src/resolve.rs").read_text()
a=code.index("fn node_of_rows(")
(out/"node.rs").write_text(code[a:code.index("\n}",a)+2])
os.environ["NODE_OF_ROWS"]=str(out/"node.rs")
rustc("generated.rs","generated","-C","link-arg="+str(out/"native.o"))
total,bundles,names,paths,layouts,valid=map(int,run(out/"generated").stdout.split())
assert total>=1_000_000 and layouts>=1_000_000
evidence["layouts"]=dict(seed="51a7e991",inputs=layouts,accepted=valid)
evidence["generated"]=dict(seed="a306bb21",each=total,accepted=dict(bundles=bundles,names=names,paths=paths))
probe=here/"oracle/ceiling.mjs"
sizes=int(run("node",probe,"library.wasm").stdout)
guard="not gs_content_fits(as_u64(data.len)) or data.len<20"
assert source.count(guard)==1
(out/"no_limit.lsrk").write_text(source.replace(guard,"data.len<20"))
run(laser,"build","no_limit.lsrk","--lean","--release","--target=wasm32","--wasm-ld-arg","-z","--wasm-ld-arg","stack-size=1048576","-o","no_limit.wasm")
rejected=run("node",probe,"no_limit.wasm",allow=True)
assert rejected.returncode and "bundle content limit at 268435457" in rejected.stdout
evidence["ceiling"]=dict(wasm=sizes,drop_reader_guard_rejected=True,comparison="Rust Scenes vs native K at 2^28 and both neighbors",table_bytes=(1<<28)-(out/"table-prefix.bin").stat().st_size+4)
original=game/crate/"src/refusal.rs"
(out/"original.rs").write_text('#[path = '+json.dumps(str(original))+'] mod original;')
os.environ["REFUSAL_SOURCE"]=str(out/"original.rs")
(out/"example.rs").write_text('#[path = '+json.dumps(str(game/crate/"examples/digest/mod.rs"))+'] mod example;\n#[path = '+json.dumps(str(game/'fixtures/lantern-field/examples/field/mod.rs'))+'] mod field;')
os.environ["SCENE_EXAMPLE"]=str(out/"example.rs")
rustc("vectors.rs","record")
vectors = run(out/"record",cwd=game).stdout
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
evidence["rungs"][3]=dict(claimed=False, reason="The adapter still links unported bodies.")
from controls import suite_record, compare_suites, verify_comparator
def cargo_suite(name,tree):
    trial=run("cargo","test","--no-fail-fast","--locked","--offline","-p",name,cwd=tree,allow=True)
    record=suite_record(trial)
    print(name,trial.returncode,record["passed"],"passed",record["failures"],flush=True)
    return record
if (here/"oracle/adapter/run.py").exists():
    exec((here/"oracle/adapter/run.py").read_text())
print(evidence["stock"], lean, counts, mutants)
(out/"evidence.json").write_text(json.dumps(evidence,indent=2).replace(str(out),"$OUT").replace(str(root),"$RUST_TREE").replace(str(here),".")+"\n")
rows=list(csv.DictReader((here/"coverage.csv").open()))
actual={str(path.relative_to(root)) for sub in ["src","tests","examples"] for path in (game/crate/sub).rglob("*.rs")}
assert len(rows)==len(actual) and {r["rust_path"] for r in rows}==actual
for row in rows:
    assert int(row["rung"])<=2
    assert int(row["rust_lines"])==(root/row["rust_path"]).read_bytes().count(b"\n"),row["rust_path"]
    assert row["kind"]!="test" or row["status"] in ("untouched","replayed")
    for file in row["k_paths"].split(): assert (here/file).is_file()
if not evidence["comparison"]["passed"]:
    sys.exit("adapter differs from stock: "+repr(evidence["comparison"]["changed"]))
