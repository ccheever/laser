import re, atexit, csv
import shutil, hashlib, json, os, platform, subprocess, sys
from pathlib import Path
from test_reports import complete

here = Path.cwd()
sys.path.insert(0, str(here.parent / "oracle"))
from run import API, LASER, RUST, SOURCES, build, run, rust, verify, join
sys.path.insert(0,str(here/"oracle"))
sys.path.insert(0,str(here/"oracle"/"adapter"))
from integrate import integrate, binding
os.chdir(here)
work = Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"txn"
os.environ["TMPDIR"] = str(work)
mode = sys.argv[1] if len(sys.argv)>1 else "check"

def joined(paths):
    return "\n".join(Path(p).read_text() for p in paths)

def turns():
    cases=[]
    for line in Path("oracle/turns.txt").read_text().splitlines():
        commit,n,*poll=map(int,line.split())
        if poll[0]==0: cases.append((commit,n,[]))
        assert cases[-1][:2]==(commit,n)
        cases[-1][2].extend(poll)
    lines=[]
    for case,(commit,n,polls) in enumerate(cases,1):
        # The case body takes the two large buffers. The test lends local
        # arrays; the wasm32 driver lends linear memory (oracle/wasm.mjs).
        lines.extend([f"fn la_txn_turn_{case}_lent(edit a: Slice[u64], edit b: Slice[u64]) -> bool:", "\tfacets fuel",
            "\tif a.len<2048 or b.len<3072: return false",
            f"\tvar data: FixedArray[u32, {len(polls)}]=fixed_new()"])
        lines.extend(f"\tdata[{j}]={v&0xffffffff}" for j,v in enumerate(polls) if v)
        lines.append(f"\treturn la_txn_replay_turn(count: {n}, commit: {str(bool(commit)).lower()}, polls: data.as_slice(), edit h: a.take_mut(2048), edit log: b.take_mut(3072))")
        lines.extend([f"pub fn test_la_txn_turn_{case}() -> bool:", "\tfacets fuel",
            "\tvar a: FixedArray[u64, 2048]=fixed_new()", "\tvar b: FixedArray[u64, 3072]=fixed_new()",
            f"\treturn la_txn_turn_{case}_lent(edit a: a.as_mut_slice(), edit b: b.as_mut_slice())"])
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
        print(p.stdout[:1500],p.stdout[-1200:],p.stderr[-1800:])
        p.check_returncode()
    result=json.loads(p.stdout)
    complete(result,src)
    assert result["ok"] and len(result["arms"])==3 and result["passed"]==code.count("pub fn test_")
    print(result)
    return result

# Use the lead's layout-unit product on every host, including LLVM 22.
os.chdir(API)
# The lead publishes exchange as the Copy closure of shared.lsrk.
# Use the same declarations in the entry and in postings.lsrk.
from imports import modules as exchange_modules, consumer
shared_source=(API/"shared.lsrk").read_text()
private,fields,_=exchange_modules(shared_source)
core=join().replace(shared_source,private)
(work/"exchange.lsrk").write_text(fields)
from snapshots import verify_inputs
base=verify_inputs(API)
os.chdir(here)
paths=[]
for g in ("lengths","text","lists","tree","graph","scene","views","leaf","observe","jobs"):
    for f in (API/g/"SOURCES").read_text().split():
        path=API/g/f
        if path.name=="text.lsrk" and "vendor" in path.parts and any(p.read_bytes()==path.read_bytes() for p in paths if p.name=="text.lsrk"): continue
        if path!=API/"tree/portable.lsrk": paths.append(path)
paths.extend(map(Path,Path("SOURCES").read_text().split()))
paths.extend([API/"projection.lsrk",API/"boundary.lsrk",API/"journal.lsrk"])
src=work/"txn.lsrk"
import style
jobs_exports=(API/"jobs/oracle/adapter/exports.lsrk").read_text()
code="\n".join([core,joined(paths),style.probes(),jobs_exports])
import products, loans
owners=loans.paths()
owner_tests=[Path("oracle")/p for p in owners]
# laser test exposes the private lists.la_child_empty at link time.
# Keep that test unit separate from frames.la_child_empty. Production
# and the Wasm replay compile all callers together with private linkage.
answers=Path("owners/answers.lsrk")
answer_tests=Path("oracle")/answers
answer_replay=loans.join("",[answers,answer_tests])
# The jobs driver imports frames.la_child_empty. Qualify only the
# unrelated private child-list constructor in the disposable flat join.
code=code.replace("la_child_empty(", "la_txn_placed_empty(")
consumers=[API/"jobs"/f for f in (API/"jobs/CONSUMERS").read_text().split()]
# Mirror the jobs producer's single-run dispatch and tree journal loans.
dispatch=API/"shared/shape_dispatch.lsrk"
code+="\n"+dispatch.read_text().split("fn la_shape_deterministic(")[0]
consumers.extend(API/"shared"/(name+".lsrk") for name in
                 ("writes","cold_context","inline_cache","paged_text"))
consumers.append(API/"tree/pages.lsrk")
code=loans.qualify_walkers(code)
services=Path("live/SHARED").read_text().split()
shared=[API/"shared"/(name+".lsrk") for name in services]
fixtures=[API/"shared"/(name+"_tests.lsrk") for name in [*services,"calculations"]]
code=loans.join(code,[API/"tree/session.lsrk",API/"tree/provider.lsrk",API/"tree/journal.lsrk",*consumers,*shared])
code=consumer(code,fields,module="exchange.lsrk")
test_code=loans.join(code,[p for p in owners if p!=answers])
code=loans.join(code,owners)
from root_cases import root_cases
test_sources=["repro/live_session.lsrk","repro/questions.lsrk","oracle/control.lsrk","oracle/publication.lsrk","oracle/undo.lsrk","oracle/product_guards.lsrk","oracle/common.lsrk","oracle/tree.lsrk","oracle/replay.lsrk","oracle/policy.lsrk",
              "oracle/retirement.lsrk","oracle/holds.lsrk","oracle/isolated.lsrk","oracle/snapshot.lsrk"]
vectors_k="\n".join([joined(test_sources),turns(),root_cases(),products.replay()])
test_replay=loans.join(test_code+"\n"+vectors_k,[p for p in owner_tests if p!=answer_tests])
replay=code+"\n"+vectors_k
replay=loans.join(replay,owner_tests+fixtures)
test_replay=loans.join(test_replay,fixtures)
# The lead's journal test imports capture directly. Here the
# transaction captures the enclosing field set instead.
test_replay=test_replay.replace(", la_style_capture,",",")
replay=replay.replace(", la_style_capture,",",")
modules=loans.stage(work,API/"shared",replay)
from audit_source import inspect_sources
inspection=inspect_sources([*Path("SOURCES").read_text().split(),*test_sources],replay,work,API,owners+owner_tests)
source_hash=hashlib.sha256(code.encode()).hexdigest()
replay_hash=hashlib.sha256(replay.encode()).hexdigest()
if mode=="snapshot":
    snapshot=json.loads(Path("evidence.json").read_text())
    assert snapshot["laser"]==(os.environ.get("K_PIN") or os.environ["LASER_PIN"]), "compiler pin changed"
    assert snapshot["source_sha256"]==source_hash, "joined production source changed"
    assert snapshot["replay_sha256"]==replay_hash, "joined transaction replay changed"
    assert snapshot["modules"]==modules
    assert snapshot["base"]==base, "base inputs changed"
    assert snapshot["audit_source"]["joined_names"]==inspection["joined_names"]
    print("snapshot matches compiler, production join, transaction replay and base inputs",source_hash)
    sys.exit()
if mode=="replay":
    test(answer_replay,"answers_test")
    test(test_replay,"fast")
    sys.exit()
if mode=="audit":
    run(sys.executable,"-B","oracle/sweep.py",*sys.argv[2:],cwd=here)
    sys.exit()
if mode not in ("check","bench","build"):
    sys.exit("usage: ./check.sh [build|bench|replay|audit|snapshot]")
if mode=="check":
    for name in ("evidence.json","pending.json","mutation.json"):
        (work/name).unlink(missing_ok=True)
    with Path("coverage.csv").open() as f:
        rows=list(csv.DictReader(f))
    for row in rows:
        actual=(RUST/row["rust_path"]).read_bytes().count(b"\n")
        assert int(row["rust_lines"])==actual,(row["rust_path"],actual)
        if row["kind"]=="test": assert row["status"]=="replayed"
    inspection["rust_lines"]=sum(int(r["rust_lines"]) for r in rows)
    audit=subprocess.Popen([sys.executable,"-B","oracle/sweep.py"],cwd=here)
    atexit.register(audit.wait)
src.write_text(code)
loans.check_names(src)
e={"modules":modules,"base":base,"audit_source":inspection,"host":platform.platform(),"source_sha256":source_hash,"replay_sha256":replay_hash}
e["rung1"]={"commands":["laser verify txn.lsrk --target={native64,wasm32} --lean --json",
    "laser build txn.lsrk --target=native64 --release --lean --static-lib libtxn.a --emit-abi . --json",
    "laser build txn.lsrk --target=wasm32 --release --lean -o txn.wasm --json"]}
for target in ["native64","wasm32"]:
    e["rung1"][target]=verify(src,target)
build(src,"native64",["--static-lib",work/"libtxn.a","--emit-abi",work])
build(src,"wasm32",["-o",work/"txn.wasm"])
if mode=="build": sys.exit()
pins=Path(os.environ.get("KPORT",API/"oracle"))
def pin(name,root):
    if name=="compiler": return os.environ.get("K_PIN") or os.environ["LASER_PIN"]
    if os.environ.get(name.upper()+"_PIN"): return os.environ[name.upper()+"_PIN"]
    path=pins/(name+"-pin")
    if path.exists(): return path.read_text().strip()
    return run("git","rev-parse","HEAD",cwd=root,capture=True).strip()
def digest(tool):
    return hashlib.sha256(Path(shutil.which(tool) or tool).read_bytes()).hexdigest()
e.update(exact3=pin("exact3",RUST),laser=pin("compiler",Path(LASER).resolve().parent),laser_sha256=digest(LASER),
         lean_sha256=digest(os.environ["LASER_LEAN_CHECK"]),
         rustc=run("rustc","--version",cwd=RUST,capture=True).strip())
flags=rust(env={**os.environ,"CARGO_PROFILE_RELEASE_LTO":"off"})
if mode=="bench":
    link=binding().split()
    run("rustc",*flags,*link,here/"oracle/bench.rs","-o",work/"bench",cwd=RUST)
    data=run(work/"bench",capture=True)
    print(data,end="")
    (work/"bench.csv").write_text(data)
    sys.exit()
e["products"]=products.check()
vectors=check_text("turns")+check_text("roots")
answers_result=test(answer_replay,"answers_test")
result=test(test_replay,"replay")
e["rung2"]={"commands":["cargo build --offline --locked --release -p exact-layout (LTO off)",
    "rustc --edition=2024 -Copt-level=3 -Cpanic=abort -Ccodegen-units=1 --extern exact_layout=... oracle/turns.rs -o turns",
    "turns and roots compared with oracle/{turns,roots}.txt","laser test style_cases.lsrk --json","laser test replay.lsrk --json","laser test answers_test.lsrk --json","laser test seed.lsrk --json"],
    "vectors":vectors,"tests":result,"answer_tests":answers_result}
style_cases,_=style.replay(sorted(set(style.vectors(here/"oracle/style.bin"))))
wasm_replay=replay+"\n"+style_cases
cases=re.findall(r"^pub fn (test_la_\w+)\(\) -> (bool|u32):",wasm_replay,re.M)
assert len(cases)==wasm_replay.count("pub fn test_")
names=[name for name,_ in cases]
assert len(names)==len(set(names))
# Preserve every audited case even when a peer adds more fixtures.
audited=Path("oracle/audited-tests.txt").read_text().splitlines()
assert set(audited)<=set(names),sorted(set(audited)-set(names))
(work/"wasm-cases.txt").write_text("\n".join(names)+"\n")
# A case with a lent-buffer body runs that body on two buffers the
# driver lends from linear memory; every other case runs its test.
driver="\n@export_abi\npub fn la_txn_replay(which: u32, edit a: Slice[u64], edit b: Slice[u64]) -> bool:\n\tfacets fuel\n"
# test_la_txn_X has the body la_txn_X_lent when its fixture is large.
lent=set(re.findall(r"^fn (la_txn_\w+_lent)\(edit a: Slice\[u64\], edit b: Slice\[u64\]\) -> bool:",wasm_replay,re.M))
heap=[]
for i,(fn,typ) in enumerate(cases):
    suffix="==0" if typ=="u32" else ""
    body=fn.replace("test_la_txn_","la_txn_",1)+"_lent"
    if body in lent:
        heap.append(fn)
        driver+=f"\tif which=={i}: return {body}(edit a:, edit b:)\n"
    else:
        driver+=f"\tif which=={i}: return {fn}(){suffix}\n"
assert len(heap)==len(lent),(len(heap),len(lent))
wasm=work/"wasm.lsrk"
wasm.write_text(wasm_replay+driver+"\treturn false\n")
build(wasm,"wasm32",["-o",work/"test.wasm"])
run("node",here/"oracle/wasm.mjs",work/"test.wasm",str(len(cases)))
e["rung2"]["wasm_cases"]=len(cases)
e["rung2"]["wasm_passed"]=names
e["rung2"]["wasm_lent_buffers"]=dict(cases=heap,words=[4096,4096],
    note="on wasm32 these cases run their _lent body on two buffers lent from linear memory; laser test runs the same body on local arrays")
e["rung2"]["commands"]+=["laser build wasm.lsrk --target=wasm32 --release --lean -o test.wasm","node oracle/wasm.mjs test.wasm <case-count>"]
def reject(source,stem,old,new):
    assert source.count(old)==1,old
    path=work/(stem+".lsrk")
    path.write_text(source.replace(old,new))
    p=subprocess.run([LASER,"test",path,"--json"],text=True,capture_output=True)
    report=json.loads(p.stdout)
    complete(report,path)
    assert p.returncode and report["failed"]>0 and not report.get("fuel_exhausted"),stem
    return dict(command="laser test "+path.name+" --json",original=old,mutated=new,
                failed=json.loads(p.stdout)["failed"])

link=binding()
run("rustc",*flags,*link.split(),here/"oracle/calc.rs","-o",work/"calc",cwd=RUST)
insertions,infinite=map(int,run(work/"calc",capture=True).split())
assert insertions==1048576 and 0<infinite<insertions
e["rung2"]["calculation"]=dict(command="rustc oracle/calc.rs against exact-layout and txn_k, then calc",
    seed="0xe7ce6e2138190001",insertions=insertions,infinite_fractions=infinite)
print("calculation inserts",insertions,"infinite fractions",infinite)
e["style_forms"]=style.check(test_code,test,link)
native=[t["name"] for r in (result,answers_result,e["style_forms"]["test"])
        for t in r["entries"][0]["tests"] if t["status"]=="passed"]
assert sorted(native)==sorted(names)
run("rustc",*flags,*link.split(),here/"oracle/lookup.rs","-o",work/"lookup",cwd=RUST)
lookup=run(work/"lookup",capture=True).strip()
print(lookup)
e["rung2"]["lookup"]=dict(command="rustc oracle/lookup.rs against txn_k, then lookup",result=lookup)
run("rustc",*flags,*link.split(),here/"oracle/percent.rs","-o",work/"percent",cwd=RUST)
ok,exp,number,precision,invalid=map(int,run(work/"percent",capture=True).split())
e["style_forms"]["percentage"]=dict(command="rustc oracle/percent.rs against exact-layout and txn_k, then percent",
    seed="0x923d7a11",valid=ok,exponent=exp,number=number,precision=precision,invalid_utf8_k_only=invalid)
print("percentage comparisons",ok+exp+number+precision,"K byte refusals",invalid)
e["rung2"]["targeted"]=[
    reject(test_replay,"seed","cursor.records=32","cursor.records=31"),
    reject(test_replay,"seed_slot","key.index>=t.initial_slots","key.index>t.initial_slots"),
    reject(test_replay,"seed_detached","if current.present or tag==LA_TXN_INSERT:","if current.present:"),
    reject(test_replay,"seed_serial","kind==0 and serial!=0 and has_children","kind==0 and has_children"),
    reject(test_replay,"seed_inside","(q.old!=q.fresh or q.inside)","q.old!=q.fresh"),
    reject(test_code+"\n"+products.replay(),"seed_product","install: argc>8","install: argc>=8"),
    reject(test_code+"\n"+style_cases,"seed_style","if property!=0: return property","if false: return property")]
suites,adapted=integrate()
e["rung3"]={"suites":suites,"products":adapted,"scope":"K drives example programs, review decisions, publication requests, undo and end cursors, frame slots, scheduling, shape and observation effects, dirty ranges, accepted-root and ancestor-count tables, link transfers and isolated answer delivery. The tree session holds shared field and removal tickets. K restores fields, moves child batches, takes the freed slot and retires holds. Rust retains typed provider views, solver callbacks, cache writes, parent reattachment, bitmap and refusal walks and async validation orchestration. The live adapter uses shared calculations, numeric chunk rows, journal tickets, dependency and keyword walks, held answer and root transfers, mark retirement and checkpoint windows. The standalone validation cursor is replay-only."}
status=audit.wait()
if not (work/"mutation.json").is_file(): raise RuntimeError(f"mutation audit exited {status} without a report")
mutations=json.loads((work/"mutation.json").read_text())
e["rung2"]["audit"]={"command":"kmutate <file> --root . --seed 1 --max <limits[file]> --jobs 2 --fast 'python3 -B oracle/mutant.py --fast' --run 'python3 -B oracle/mutant.py'",
    "retained":json.loads((work/"retained.json").read_text()),
    "limits":{name:len(items) for name,items in mutations.items()},"exit":status,"cases":mutations,"exceptions":"mutation-survivors.tsv"}
(work/"pending.json").write_text(json.dumps(e,indent=2)+"\n")
assert status==0
assert all(x["exit"]==0 and x["passed"]>0 and x["ignored"]==0 for x in e["rung3"]["suites"])
