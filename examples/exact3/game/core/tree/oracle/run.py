import hashlib, json, os, platform, re, struct, subprocess, sys
from pathlib import Path

here = Path(__file__).resolve().parent
tree = here.parent
core = tree.parent
laser = os.environ["LASER"]
mode = sys.argv[1]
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
pre = sources(core,"base/join")+sources(core/"world")+sources(core/"pose")
if "fn gd_reader(" not in pre:
    delivery=core/"delivery"
    pre+=(delivery/"reader.lsrk").read_text()+"\n"+(delivery/"vendor/game/data/codec.lsrk").read_text()+"\n"
source = sources(tree)
full = pre+source
names = re.findall(r"^(?:pub )?(?:fn|record|sum|const|owner) (\w+)",full,re.M)
assert len(names)==len(set(names))
assert not set(re.findall(r"\b((?:gd|gc)_\w+)\(",full))-set(names)
Path("tree.lsrk").write_text(full)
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
pin = Path(os.getenv("KPORT","."))/"compiler-pin"
receipt = dict(host=platform.platform(),exact3="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
    compiler=pin.read_text().strip() if pin.exists() else os.environ.get("COMPILER_PIN",hashlib.sha256(Path(laser).read_bytes()).hexdigest()),
    joined_sha256=hashlib.sha256(full.encode()).hexdigest(),rung1=dict(commands=log.copy(),sites=lean))
log.clear()
game = Path(os.environ["RUST_TREE"])/"game"
receipt["rustc"]=run("rustc","--version",cwd=game).strip()
assert receipt["rustc"].startswith("rustc 1.100.1 ")
fixtures = (game/"core/tests/hier/main.rs").read_text()
Path("fixtures.rs").write_text(fixtures[fixtures.index("macro_rules!"):fixtures.index("#[path")]+fixtures[fixtures.index("use exact_game_core::math"):])
target = Path(os.environ["CARGO_TARGET_DIR"])
def compile_driver(name,release=False,extra=(),game=game,target=target):
    args=["--release"] if release else []
    messages=run("cargo","build","--offline","--locked","-p","exact-game-core","--message-format=json",*args,cwd=game,save="cargo.jsonl")
    libs=sorted({"-Ldependency="+str(Path(f).parent) for line in messages.splitlines() for f in json.loads(line).get("filenames",[])})
    d = target/("release" if release else "debug")
    Path(name+".rs").write_text((here/(name+".rs")).read_text())
    os.environ["CARGO_PKG_NAME"]="exact-game-core"
    run("rustc","--edition=2021",Path.cwd()/(name+".rs"),"--extern","exact_game_core="+str(d/"libexact_game_core.rlib"),*libs,*extra,"-o",Path.cwd()/name,cwd=game)
if mode=="bench":
    from bench import bench
    run("python3",here/"adapter/overlay.py")
    bench(run,compile_driver,game,target)
    sys.exit(0)
history=(game/"core/tests/hier/history.rs").read_text()
Path("broken.rs").write_text(re.search(r"type Forged = .*",history)[0]+"\n"+history[history.index("const BROKEN:"):history.index("\n];")+3])
Path("validation.rs").write_text((here/"validation.rs").read_text())
Path("trace.rs").write_text((here/"trace.rs").read_text())
compile_driver("record")
vectors=run("./record",save="vectors.txt").splitlines()
rows=[r for r in vectors if r[0].isdigit()]
assert Path("vectors.txt").read_bytes()==(here/"vectors.txt").read_bytes()
assert len(rows)==int(run("node",here/"wasm.mjs",save="wasm.log"))
saved=[r.split()[1:] for r in vectors if r.startswith("v ")]
def literal(data):
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'
data=b''.join(struct.pack("<7Q",*map(int,r.split())) for r in rows)
tests="const GC_TREE_CURSORS: Slice[u8]="+literal(data)+"\n"+(here/"replay.lsrk").read_text()
tests+=(here/"private.lsrk").read_text()
tests+=(here/"branches.lsrk").read_text()
for i,case in enumerate(saved):
    blob=literal(b"".join(struct.pack("<Q",int(x)) for x in case))
    tests+=f"\npub fn test_gc_tree_saved_{i}() -> bool:\n\treturn gc_tree_replay_validation({blob})\n"
messages=[r.split(" ",4)[1:] for r in vectors if r.startswith("m ")]
for code,c,p,message in messages:
    tests+=f"\npub fn test_gc_tree_text_{code}() -> bool:\n\treturn gc_tree_text(code: {code}, child: {c}, parent: {p}, expected: {literal(message.encode())})\n"
tests+=(here/"trace.lsrk").read_text()
for i,case in enumerate(sorted(Path.cwd().glob("trace*.bin"))):
    assert case.read_bytes()==bytes.fromhex((here/(case.stem+".hex")).read_text())
    blob=literal(case.read_bytes())
    tests+=f"\npub fn test_gc_tree_edits_{i}() -> u32:\n\treturn gc_tree_trace({blob})\n"
Path("before").write_text(pre)
Path("after").write_text(tests)
Path("tests.lsrk").write_text(full+tests)
output=run(laser,"test","tests.lsrk","--target=native64",save="tests.log")
print(output[-500:])
edits=[
    ("dead","r.rule=1","r.rule=4"),
    ("sibling","r.rule=2","r.rule=4"),
    ("end","if (first==none)!=(last==none):","if false:"),
    ("list","r.entity=id","r.entity=e"),
    ("cycle","if trees: r.rule=5","if trees: r.rule=4"),
    ("miss","if rows[i*7+1]!=none and seen[i]==0:","if false:"),
    ("reserve","if r.count>indices.len:","if r.count>=indices.len:"),
    ("charge","cap=4","cap=3"),
    ("expand","indices[used]=first+j","indices[used]=first"),
    ("cross","if front==back:", "if front!=back:"),
    ("forward","front: next, back:", "front: front, back:"),
    ("reverse","front: rev.back, back: rev.front","front: rev.front, back: rev.back"),
    ("child","if not child_live:", "if false:"),
    ("parent","code: 1, child: parent", "code: 1, child: child"),
    ("self","if child==parent: code=2","if child==parent: code=3"),
    ("ancestor","ancestor==child: code=3","ancestor==child: code=2"),
    ("same","parent==old: code=7","parent==old: code=1"),
    ("singular","inverse_finite): code=4","inverse_finite): code=5"),
    ("finite","unchecked_root): code=5","unchecked_root): code=4"),
    ("root","if x==top: return GcTreeVisit","if x==top or ascending: return GcTreeVisit"),
    ("first","row.first=value","row.first=GC_TREE_NONE"),
    ("order","order[j]=v","order[j]=order[i]"),
    ("retry","if n==order.len: return GD_NONE","if n==order.len: return 0"),
    ("queue","if mark and moved[0]>=moved.len-1: return full", "if mark and moved[0]>=moved.len-1: return r"),
    ("movement","let n=moved[0]+1","let n=moved[0]"),
    ("wrap","if r.serial==0: r.serial=1","if r.serial==0: r.serial=2"),
    ("stale","if not alive or index>=epochs.len:", "if index>=epochs.len:"),
    ("revision","return since<started","return since<=started"),
    ("reset","epochs[i]=0","epochs[i]=1"),
    ("stored","flags=flags|9","flags=flags|8"),
    ("matrix","if not frame.has_matrix: return true","if frame.has_matrix: return true"),
    ("keep","m: inv, o: gc_pose_frame_affine(w)","m: gc_pose_frame_affine(w), o: inv"),
    ("breaks","if plan.descend==0: break","if plan.descend!=0: break"),
    ("above","if posed and above!=GC_TREE_COVERED", "if false and above!=GC_TREE_COVERED"),
    ("work","count: r.compositions, present: local","count: r.compositions+1, present: local"),
    ("word","bits=bits&(links|poses|matrices)","bits=bits&(links|matrices)"),
    ("last","start>0xffffffc0","start>=0xffffffc0"),
    ("page","page<matrices","page<=matrices"),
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
    ("digits","buf[at]=118","buf[at]=117"),
]
cases=[]
for name,opts,part in [("wide",["--test","suite"],"hier::"),("unit",["--lib"],"hier_tests::")]:
    results=run("cargo","test","--offline","--locked","-p","exact-game-core",*opts,"--",part,"--include-ignored",cwd=game,save="original-"+name+".log")
    cases+=re.findall(r"^test (hier(?:_tests)?::\S+) \.\.\. ok$",results,re.M)
assert sorted(cases)==(here/"cases.txt").read_text().splitlines()
from mutate import check
check(laser,full,tests,edits)
receipt["rung2"]=dict(commands=log+["laser test mutants.lsrk --target=native64"],reference_cases=len(cases),cursors=len(rows),wasm_cursors=len(rows),saved=len(saved),messages=len(messages),edits=60,mutants=[e[0] for e in edits],tests=tests.count("pub fn test_gc_"))
log.clear()
run("python3",here/"adapter/run.py",save="integrated.log")
receipt["rung3"]=json.loads(Path("integration.json").read_text())
print(json.dumps(receipt["rung3"],indent=2))
(tree/"evidence.json").write_text(json.dumps(receipt,indent=2)+"\n")
