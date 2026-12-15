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
fixtures = (game/"core/tests/hier/main.rs").read_text()
Path("fixtures.rs").write_text(fixtures[fixtures.index("macro_rules!"):fixtures.index("#[path")]+fixtures[fixtures.index("use exact_game_core::math"):])
target = Path(os.environ["CARGO_TARGET_DIR"])
def compile_driver(name,release=False,extra=()):
    args=["--release"] if release else []
    messages=run("cargo","build","--offline","--locked","-p","exact-game-core","--message-format=json",*args,cwd=game,save="cargo.jsonl")
    libs=sorted({"-Ldependency="+str(Path(f).parent) for line in messages.splitlines() for f in json.loads(line).get("filenames",[])})
    d = target/("release" if release else "debug")
    Path(name+".rs").write_text((here/(name+".rs")).read_text())
    os.environ["CARGO_PKG_NAME"]="exact-game-core"
    run("rustc","--edition=2021",Path.cwd()/(name+".rs"),"--extern","exact_game_core="+str(d/"libexact_game_core.rlib"),*libs,*extra,"-o",Path.cwd()/name,cwd=game)
compile_driver("record")
rows=run("./record",save="cursor.txt").splitlines()
def literal(data):
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'
data=b''.join(struct.pack("<7Q",*map(int,r.split())) for r in rows)
tests="const GC_TREE_CURSORS: Slice[u8]="+literal(data)+"\n"+(here/"replay.lsrk").read_text()
Path("tests.lsrk").write_text(source+tests)
output=run(laser,"test","tests.lsrk","--target=native64",save="tests.log")
print(output[-500:])
edits=[
    ("cross","if front==back:", "if front!=back:"),
    ("forward","front: next, back:", "front: front, back:"),
    ("reverse","front: rev.back, back: rev.front","front: rev.front, back: rev.back"),
]
for name,old,new in edits:
    assert source.count(old)==1,old
    Path("mutant.lsrk").write_text(source.replace(old,new)+tests)
    trial=subprocess.run([laser,"test","mutant.lsrk","--target=native64"],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    Path(name+".log").write_text(trial.stdout)
    assert trial.returncode and "FAIL test_gc_tree_" in trial.stdout,(name,trial.stdout[-500:])
receipt["rung2"]=dict(commands=log+["laser test mutant.lsrk --target=native64 per edit"],cursors=len(rows),mutants=[e[0] for e in edits],tests=tests.count("pub fn test_gc_"))
(tree/"evidence.json").write_text(json.dumps(receipt,indent=2)+"\n")
