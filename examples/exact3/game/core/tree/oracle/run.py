import hashlib, json, os, platform, re, struct, subprocess, sys
from pathlib import Path

here = Path(__file__).resolve().parent
tree = here.parent
core = tree.parent
laser = os.environ["LASER"]
mode = sys.argv[1]
# The compiler that runs is the one the receipt names (R3). Its own version
# line gives the hash; K_PIN must name the same one, and so must LASER_PIN
# and $KPORT/compiler-pin wherever they exist. No source is optional for
# the binary and K_PIN, and the receipt lists every source compared.
def installed():
    out = subprocess.run([laser,"--version"],stdout=subprocess.PIPE,text=True,check=True).stdout
    found = re.findall(r"\bgit=([0-9a-f]{40})\b",out)
    assert len(found)==1, out
    return found[0]
def pins():
    named = {"laser --version": installed(), "K_PIN": os.environ["K_PIN"]}
    if os.environ.get("LASER_PIN"):
        named["LASER_PIN"] = os.environ["LASER_PIN"]
    pin = Path(os.environ["KPORT"])/"compiler-pin" if os.environ.get("KPORT") else None
    if pin and pin.is_file():
        named["$KPORT/compiler-pin"] = pin.read_text().strip()
    assert len(set(named.values()))==1, named
    return named
compiler_sources = pins()
log = []
def run(*cmd, cwd=None, save=None):
    line = " ".join(str(s).replace(str(Path.cwd()),".").replace(os.environ["CARGO_TARGET_DIR"],"$CARGO_TARGET_DIR") for s in cmd if not str(s).startswith("-Ldependency")).replace(laser, "laser").replace(str(here), "oracle")
    print(line, flush=True)
    log.append(line)
    result = subprocess.run(cmd, cwd=cwd, stdout=subprocess.PIPE, text=True)
    if save:
        Path(save).write_text(result.stdout)
    if result.returncode or not save:
        print(result.stdout[-1600:])
    result.check_returncode()
    return result.stdout

def sources(folder, manifest="join"):
    return "".join((folder/p).read_text().rstrip()+"\n" for p in (folder/manifest).read_text().splitlines() if p)
sys.path.insert(0, str(here))
from replay import look
pre = sources(core,"base/join")+sources(core,"base/data.join")+look(core)+sources(core/"world")+sources(core/"pose")
source = sources(tree)
full = pre+source
names = re.findall(r"^(?:pub )?(?:fn|record|sum|const|owner) (\w+)",full,re.M)
assert len(names)==len(set(names))
assert not set(re.findall(r"\b((?:gd|gc)_\w+)\(",full))-set(names)
Path("tree.lsrk").write_text(full)
# Tree vendors no file of examples/exact3/base. Its game/math copies are
# the published files byte for byte; only the replay of between reads them.
assert not (tree/"vendor/base").exists()
published=tree.parent.parent/"math"
for copy in sorted((tree/"vendor/game/math").rglob("*.lsrk")):
    assert copy.read_bytes()==(published/copy.relative_to(tree/"vendor/game/math")).read_bytes(), copy
lean = {}
for target in ["native64","wasm32"]:
    opt = "--target="+target
    result=json.loads(run(laser,"verify","tree.lsrk",opt,"--lean","--json",save=target+".json"))
    assert result["ok"] and result["lean_certify_ok"] and result["verification_mode"]=="lean4"
    proved = result["lean_approved_sites"]
    lean[target] = dict(approved=proved,residual=result["lean_total_sites"]-proved)
    args = ["--emit-abi","abi","--static-lib","libtree.a"] if target=="native64" else ["-o","tree.wasm"]
    run(laser,"build","tree.lsrk",opt,"--release","--lean",*args,save=target+".log")
if mode=="build":
    sys.exit(0)
receipt = dict(host=platform.platform(),
    exact3=os.environ["EXACT3_PIN"],
    compiler=os.environ["K_PIN"],compiler_sources=sorted(compiler_sources),
    joined_sha256=hashlib.sha256(full.encode()).hexdigest(),rung1=dict(commands=log.copy(),sites=lean))
log.clear()
game = Path(os.environ["RUST_TREE"])/"game"
receipt["rustc"]=run("rustc","--version",cwd=game).strip()
assert receipt["rustc"].startswith("rustc 1.100.1 ")
fixtures = (game/"core/tests/hier/main.rs").read_text()
Path("fixtures.rs").write_text(fixtures[fixtures.index("macro_rules!"):fixtures.index("#[path")]+fixtures[fixtures.index("use exact_game_core::math"):])
def compile_driver(name,release=False,extra=(),game=game):
    args=["--release"] if release else []
    messages=run("cargo","build","--offline","--locked","-p","exact-game-core","--message-format=json",*args,cwd=game,save="cargo.jsonl")
    files={Path(f) for line in messages.splitlines() for f in json.loads(line).get("filenames",[])}
    libs=sorted({"-Ldependency="+str(f.parent) for f in files})
    lib,=(f for f in files if f.name=="libexact_game_core.rlib")
    Path(name+".rs").write_text((here/(name+".rs")).read_text())
    os.environ["CARGO_PKG_NAME"]="exact-game-core"
    run("rustc","--edition=2021",Path.cwd()/(name+".rs"),"--extern","exact_game_core="+str(lib),*libs,*extra,"-o",Path.cwd()/name,cwd=game)
if mode=="bench":
    from bench import bench
    run("python3",here/"adapter/overlay.py")
    bench(compile_driver,game)
    sys.exit(0)
history=(game/"core/tests/hier/history.rs").read_text()
Path("broken.rs").write_text(re.search(r"type Forged = .*",history)[0]+"\n"+history[history.index("const BROKEN:"):history.index("\n];")+3])
Path("validation.rs").write_text((here/"validation.rs").read_text())
Path("trace.rs").write_text((here/"trace.rs").read_text())
breaks=(game/"core/tests/hier/breaks.rs").read_text()
Path("breaks.rs").write_text(breaks[breaks.index("type Between ="):])
Path("between.rs").write_text((here/"between.rs").read_text())
Path("registration.rs").write_text((here/"registration.rs").read_text())
Path("forged.rs").write_text((here/"forged.rs").read_text())
Path("codec_vectors.rs").write_text((here/"codec_vectors.rs").read_text())
reads=(game/"core/tests/hier/reads.rs").read_text()
a=reads.index("#[test]\nfn every_free_function")
b=reads.index("/// An entity detached",a)
guards=reads[a:b].replace("#[test]\nfn ","pub(super) fn ").replace("free_functions_are_listed(","record_signatures(")
Path("reads.rs").write_text(reads[:a]+guards+reads[b:]+"\n"+(here/"inspection.rs").read_text())
follow=(game/"core/tests/hier/follow.rs").read_text()
# Capture both registrations without changing their makers, assertions or arguments.
parts=follow.rsplit("#[test]",1)
case=parts[1].replace("fn a_capability_cannot_register_the_cores_list_or_another_capabilitys()", "pub(super) fn observe()")
for game_type in ["Claims","Twice"]:
    line=next(l for l in case.splitlines() if f"Sim::new::<{game_type}>" in l)
    case=case.replace(line,line+f"\n    registry_case(&refused,{game_type}::registration().lists());")
Path("follow.rs").write_text(parts[0]+case)
os.environ["CARGO_MANIFEST_DIR"]=str(game/"core")
from generate import generate
generated=generate(here,game,compile_driver,run)
compile_driver("record")
vectors=run("./record",save="vectors.txt").splitlines()
rows=[r for r in vectors if r[0].isdigit()]
assert Path("vectors.txt").read_bytes()==(here/"vectors.txt").read_bytes()
assert len(rows)==int(run("node",here/"wasm.mjs",save="wasm.log"))
# The edit traces the recorder wrote are the committed ones.
traces=sorted(Path.cwd().glob("trace*.bin"))
assert [t.stem for t in traces]==[t.stem for t in sorted(here.glob("trace*.hex"))]
for case in traces:
    assert case.read_bytes()==bytes.fromhex((here/(case.stem+".hex")).read_text())
from replay import assemble
tests, replayed=assemble(tree, core, vectors)
Path("before").write_text(pre)
Path("after").write_text(tests)
Path("tests.lsrk").write_text(full+tests)
from replay import passes
count=tests.count("pub fn test_gc_")
line="laser test tests.lsrk --target=native64 --json --native-timeout-ms 3600000"
print(line, flush=True)
log.append(line)
assert passes(laser,"tests.lsrk",Path.cwd(),count)
print(f"{count}/{count} replay tests passed in three arms", flush=True)
edits=[
    ("dead","r.rule=1","r.rule=4"),
    ("loans","if rows.len%7!=0 or seen.len<n:","if false:"),
    ("query","if (faults&0x4000000)!=0:","if true:"),
    ("owner","if rows[i*7]==none:","if false:"),
    ("total","size>0xffffffff-r.count","size>=0xffffffff-r.count"),
    ("sentinel","or ((rows[base+6]>>(field-1))&1)!=0",""),
    ("predecessor","field: 2+j","field: 3"),
    ("successor","field: 2+j","field: 2"),
    ("sibling","r.rule=2","r.rule=4"),
    ("end","if (first==none)!=(last==none):","if false:"),
    ("list","r.entity=id","r.entity=e"),
    ("cycle","if trees: r.rule=5","if trees: r.rule=4"),
    ("miss","if rows[i*7+1]!=none and seen[i]==0:","if false:"),
    ("reserve","if r.count>indices.len:","if r.count>=indices.len:"),
    ("charge","cap=4","cap=3"),
    ("expand","indices[used]=first+j","indices[used]=first"),
    ("cross","if (some&2)!=0 and front==back:", "if (some&2)!=0 and front!=back:"),
    ("forward","front: next, back:", "front: front, back:"),
    ("reverse","front: rev.back, back: rev.front","front: rev.front, back: rev.back"),
    ("child","if not child_live:", "if false:"),
    ("parent","code: 1, child: parent", "code: 1, child: child"),
    ("self","if has_parent and child==parent: code=2","if has_parent and child==parent: code=3"),
    ("ancestor","ancestor==child: code=3","ancestor==child: code=2"),
    ("same","parent==old): code=7","parent==old): code=1"),
    ("singular","inverse_finite): code=4","inverse_finite): code=5"),
    ("finite","unchecked_root): code=5","unchecked_root): code=4"),
    ("root","if x==top: return GcTreeVisit","if x==top or ascending: return GcTreeVisit"),
    ("first","row.first=value","row.first=GC_TREE_NONE"),
    ("order","order[j]=v","order[j]=order[i]"),
    ("retry","if n==order.len: return GD_NONE","if n==order.len: return 0"),
    ("queue","if mark and moved[0]>=moved.len-1: return full", "if mark and moved[0]>=moved.len-1: return r"),
    ("movement","let n=moved[0]+1","let n=moved[0]"),
    ("wrap","if r.serial==0: r.serial=1","if r.serial==0: r.serial=2"),
    ("stale","if alive and as_u64(index)<len: r.some=1", "if as_u64(index)<len: r.some=1"),
    ("revision","return since<started","return since<=started"),
    ("reset","return GcTreeStartOver(serial: 0, clear: 1)","return GcTreeStartOver(serial: 0, clear: 0)"),
    ("stored","flags=flags|9","flags=flags|8"),
    ("matrix","if not frame.has_matrix: return true","if frame.has_matrix: return true"),
    ("keep","m: inv, o: gc_pose_frame_affine(w)","m: gc_pose_frame_affine(w), o: inv"),
    ("breaks","if plan.descend==0: break","if plan.descend!=0: break"),
    ("above","if posed and above!=GC_TREE_COVERED", "if false and above!=GC_TREE_COVERED"),
    ("work","count: r.compositions, present: local","count: r.compositions+1, present: local"),
    ("word","bits=bits&(links|poses|matrices)","bits=bits&(links|matrices)"),
    ("last","start>0xffffffc0","start>=0xffffffc0"),
    ("page","page<matrices","page<=matrices"),
    ("sortspace","pairs.len%2!=0 or scratch.len<pairs.len","pairs.len%2!=0 and scratch.len<pairs.len"),
    ("stable","if prior!=value:","if true:"),
    ("merge","right=b[j]<=a[i]","right=b[j]<a[i]"),
    ("short","if r.count==dst.len:", "if r.count==dst.len or r.count==1:"),
    ("mergecost","p.merged+=1","p.merged+=2"),
    ("unplace","else if member: p.action=2","else if member: p.action=1"),
    ("placed","if p.action==1: flags=flags|4","if p.action==2: flags=flags|4"),
    ("early","if not tested: return GcTreeStep","if tested: return GcTreeStep"),
    ("moved","if moved: return GcTreeStep","if not moved: return GcTreeStep"),
    ("inject","if bit>=36: return mask","if bit>=35: return mask"),
    ("count","work.memo+=delta.memo","work.memo+=delta.placed"),
    ("restore","return GcTreePending(moved: 0, breaks: 0)","return GcTreePending(moved: 1, breaks: 0)"),
    ("tag","if j>=5:","if j>=4:"),
    ("fields","fields[5]=present","fields[5]=as_u64(seen)"),
    ("decode","if some!=0:","if some==0:"),
    ("require","if ((seen>>i)&1)==0:", "if false:"),
    ("error","it is under itself","it is under another"),
    ("probe","if plan.action==3: r.op=1","if plan.action==3: r.op=2"),
    ("walklimit","if r.at<roots:\n\t\t\tr.op=7","if r.at<=roots:\n\t\t\tr.op=7"),
    ("writelimit","if r.at<rows: r.op=9","if r.at<=rows: r.op=9"),
    ("report","if done==4 and (faults&32)==0:","if done==4:"),
    ("flat","if done==3 and (faults&16)!=0:","if false:"),
    ("feed","if (mode&2)!=0: return 5","if (mode&2)==0: return 5"),
    ("chain","if count==total: r.mode=1","if count!=total: r.mode=1"),
    ("grow","if count>=limit: return 0","if count>limit: return 0"),
    ("presence","if has:\n\t\tp.request=1","if not has:\n\t\tp.request=1"),
    ("advance","s.word=word+1","s.word=word"),
    ("observe","if not observed: return c","if observed: return c"),
    ("runerror","r.offset=bytes.len&0xfffffffc","r.offset=bytes.len"),
    ("digits","buf[at]=118","buf[at]=117"),
    # The audit's presence mutants b3, b5 and b6 (AUDIT.md, G1).
    ("audit_b3","if (some&2)!=0 and front==back:","if front==back:"),
    ("audit_b5","some: 3|(gc_tree_bit(some:, bit: 4)<<2))","some: 3)"),
    ("audit_b6","if (some&1)!=0:\n\t\tpath[depth*2]=previous","if previous!=GC_TREE_NONE:\n\t\tpath[depth*2]=previous"),
]
cases=[]
for name,opts,part in [("wide",["--test","suite"],"hier::"),("unit",["--lib"],"hier_tests::")]:
    results=run("cargo","test","--offline","--locked","-p","exact-game-core",*opts,"--",part,"--include-ignored",cwd=game,save="original-"+name+".log")
    cases+=re.findall(r"^test (hier(?:_tests)?::\S+) \.\.\. ok$",results,re.M)
assert sorted(cases)==(here/"cases.txt").read_text().splitlines()
from mutate import check, survivors
edits.extend(survivors(here))
check(laser,full,tests,edits)
receipt["rung2"]=dict(
    commands=log+["laser test mutants.lsrk --target=native64 --json --native-timeout-ms 3600000"],reference_cases=len(cases),
    generated=generated,wasm_cursors=len(rows),**replayed,
    mutants=[e[0] for e in edits],tests=count,
    vectors_sha256=hashlib.sha256(Path("vectors.txt").read_bytes()).hexdigest(),
    test_join_sha256=hashlib.sha256(Path("tests.lsrk").read_bytes()).hexdigest())
# The same compiler, by every source, at the end as at the start: a pin
# that moves during the run fails it.
assert pins()==compiler_sources and receipt["compiler"]==compiler_sources["laser --version"]
Path("replay.json").write_text(json.dumps(receipt,indent=2)+"\n")
if mode=="replay":
    sys.exit(0)
log.clear()
run("python3",here/"adapter/run.py",save="integrated.log")
from evidence import write
write(Path.cwd(), Path.cwd())
