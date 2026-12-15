import shutil, hashlib, json, os, platform, subprocess, sys
from pathlib import Path

here = Path.cwd()
sys.path.insert(0, str(here.parent / "oracle"))
from run import API, LASER, RUST, SOURCES, build, run, rust, verify
from groups import names
sys.path.insert(0,str(here/"oracle"/"adapter"))
from integrate import integrate, binding
os.chdir(here)
work = Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"txn"
os.environ["TMPDIR"] = str(work)
mode = sys.argv[1] if len(sys.argv)>1 else "check"

def joined(paths):
    return "\n".join(Path(p).read_text() for p in paths)

def turns():
    lines = []
    case = 0
    for line in Path("oracle/turns.txt").read_text().splitlines():
        commit,n,units,spent,remaining,result,value = map(int,line.split())
        if units==0:
            case+=1
            start="commit_txn()" if commit else f"rollback_txn({n})"
            lines.extend([f"pub fn test_la_txn_turn_{case}() -> bool:",
                "\tfacets fuel", f"\tvar cursor=la_layout_job_{start}",
                "\tvar prior: FixedArray[u32, 192]=fixed_new()",
                "\tvar limit: u32=0",f"\tvar count: u32={n}",
                "\tvar dirty=count!=0","\tfor i in 0..<count:",
                "\t\tprior[i]=limit","\t\tlimit=i+2","\tvar b=la_budget_new(0)"])
        lines.extend([f"\tb=la_budget_new({units})",
            f"\tif la_txn_poll_limit(edit cursor:, edit budget: b, edit count:, edit dirty:, edit limit:, prior: prior.as_slice())!={str(result>=0).lower()}: return false",
            f"\tif b.spent!={spent} or b.remaining!={remaining} or limit!={value}: return false"])
        if result>=0:
            lines.append(f"\treturn cursor.replayed=={result}")
    return "\n".join(lines)+"\n"

def check_text(name):
    shutil.copyfile(RUST/"layout/api/examples/common/mod.rs",work/"common.rs")
    shutil.copyfile(here/f"oracle/{name}.rs",work/f"{name}.rs")
    run("rustc",*flags,work/f"{name}.rs","-o",work/name,cwd=RUST)
    got=run(work/name,capture=True)
    (work/f"{name}.txt").write_text(got)
    assert got==Path(f"oracle/{name}.txt").read_text(),name
    return len(got.splitlines())

def test(code,stem):
    src=work/(stem+".lsrk")
    src.write_text(code)
    p=subprocess.run([LASER,"test",src,"--json"],text=True,capture_output=True)
    if p.returncode:
        print(p.stdout[-1200:],p.stderr[-1800:])
        p.check_returncode()
    result=json.loads(p.stdout)
    assert result["ok"] and len(result["arms"])==3 and result["passed"]==code.count("pub fn test_")
    print(result)
    return result

paths=[API/f for f in SOURCES]+[API/g/f for g in ("lengths","tree") for f in (API/g/"SOURCES").read_text().split()]+list(map(Path,Path("SOURCES").read_text().split()))
src=work/"txn.lsrk"
import style
code=joined(paths)+"\n"+style.probes()
src.write_text(code)
names([src])
e={"host":platform.platform(),"source_sha256":hashlib.sha256(code.encode()).hexdigest()}
e["rung1"]={"commands":["laser verify txn.lsrk --target={native64,wasm32} --lean --json",
    "laser build txn.lsrk --target=native64 --release --lean --static-lib libtxn.a --emit-abi . --json",
    "laser build txn.lsrk --target=wasm32 --release --lean -o txn.wasm --json"]}
for target in ["native64","wasm32"]:
    e["rung1"][target]=verify(src,target)
build(src,"native64",["--static-lib",work/"libtxn.a","--emit-abi",work])
build(src,"wasm32",["-o",work/"txn.wasm"])
if mode=="build": sys.exit()
pins=Path(os.environ.get("KPORT",API/"oracle"))
e.update(exact3=(pins/"exact3-pin").read_text().strip(),laser=(pins/"compiler-pin").read_text().strip(),
         rustc=run("rustc","--version",cwd=RUST,capture=True).strip())
flags=rust(env={**os.environ,"CARGO_PROFILE_RELEASE_LTO":"off"})
if mode=="bench":
    link=binding().split()
    run("rustc",*flags,*link,here/"oracle/bench.rs","-o",work/"bench",cwd=RUST)
    data=run(work/"bench",capture=True)
    print(data,end="")
    (work/"bench.csv").write_text(data)
    sys.exit()
from root_cases import root_cases
vectors=check_text("turns")+check_text("roots")
replay=code+"\n"+Path("oracle/tree.lsrk").read_text()+"\n"+Path("oracle/replay.lsrk").read_text()+"\n"+turns()+root_cases()
result=test(replay,"replay")
e["rung2"]={"commands":["cargo build --offline --locked --release -p exact-layout (LTO off)",
    "rustc --edition=2024 -Copt-level=3 -Cpanic=abort -Ccodegen-units=1 --extern exact_layout=... oracle/turns.rs -o turns",
    "turns and roots compared with oracle/{turns,roots}.txt","laser test styles.lsrk --json","laser test replay.lsrk --json","laser test seed.lsrk --json"],
    "vectors":vectors,"tests":result}
mut=work/"seed.lsrk"
mut.write_text(replay.replace("cursor.records=32","cursor.records=31",1))
p=subprocess.run([LASER,"test",mut,"--json"],text=True,capture_output=True)
assert p.returncode and json.loads(p.stdout)["failed"]>0,p
e["rung2"]["mutations_rejected"]=1
e["style_forms"]=style.check(code,test,binding())
e["rung3"]={"suites":integrate(),"scope":"K owns queue, admission gates, style targets and end scheduling. Rust services job and tree effects."}
Path("evidence.json").write_text(json.dumps(e,indent=2)+"\n")
assert all(x["exit"]==0 and x["passed"]>0 and x["ignored"]==0 for x in e["rung3"]["suites"])
