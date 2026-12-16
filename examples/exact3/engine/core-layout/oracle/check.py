"""Build outside the source tree. No production K is generated from Rust."""
import collections
from concurrent.futures import ThreadPoolExecutor
import audit
import inline_cases, size_cases
from tree import orphan_source
import hashlib
import json
import os
import platform
import re
import shutil
import struct
import subprocess
import sys
from pathlib import Path

root = Path.cwd()
env = os.environ
work = Path(env["work"]).resolve()
k_only = sys.argv[1:] == ["k-only"]
if not k_only: rust = Path(env["RUST_TREE"]).resolve()
ref = work/"ref"
abi = work/"abi"
laser = env["LASER"]
commands = collections.defaultdict(list)
bench = sys.argv[1:] == ["bench"]
rung = "1"


from results import report

def run(*args, cwd=work, reject=False):
    cmd = [str(a) for a in args]
    label = " ".join(cmd).replace(laser, "laser").replace(str(work), "$work").replace(str(root), ".").replace(env["CARGO_TARGET_DIR"], "$CARGO_TARGET_DIR")
    commands[rung].append(label)
    print(label, file=sys.stderr, flush=True)
    p = subprocess.run(cmd, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if cmd==[str(Path(env["CARGO_TARGET_DIR"])/"release/record")]:
        sample, sep, rows=p.stdout.partition("\n")
        assert sep and sample.startswith("loans [") and p.returncode==0, p.stdout[-800:]
        (work/"loans.json").write_text(sample[6:])
        return rows
    if cmd[0:2]==[laser,"test"]:
        return report(p,cmd[2],(cwd/cmd[2]).read_text(),reject)
    if not p.returncode:
        return p.stdout
    print(p.stdout[-5000:], file=sys.stderr)
    raise SystemExit("unexpected result: "+label)


def join(paths):
    return "\n".join((root/p).read_text() for p in paths)


production = join(["vendor/layout/api/shared.lsrk", "types.lsrk", "templates.lsrk", "table.lsrk","leaf.lsrk","modal.lsrk","inline.lsrk","terminal.lsrk","math.lsrk","vendor/base/text.lsrk","text_edit.lsrk","windows.lsrk",
    "vendor/layout/api/core/budget.lsrk","lib.lsrk","undo.lsrk","unmount.lsrk","state.lsrk",
    "convert.lsrk","leaf/reservation.lsrk","leaf/select.lsrk","observations.lsrk","flush.lsrk","paragraph.lsrk"])+"\n"+inline_cases.owner_source()+"\n"+size_cases.owner_source()+"\n"+audit.section_source()
def unique_names(k):
    names = re.findall(r"^(?:pub )?(?:fn|const|record|sum|owner) +([a-zA-Z_]\w*)", k, re.M)
    duplicates = [name for name,n in collections.Counter(names).items() if n>1]
    if duplicates:
        raise ValueError(f"duplicate joined names {duplicates}")

unique_names(production)
def targeted():
    from sweep import common_inputs
    mutations={}
    signatures={}
    resumed=[]
    for line in (root/"oracle/mutations.txt").read_text().splitlines():
        if line.startswith("#"):
            ops=list(map(int,line[1:].split()))
            group=next(files for which,files in audit.modules.items() if set(ops)<=set(which))
            common=audit.suite(group[-1],ops)
            continue
        name,a,b=line.split(" | ")
        # Shared predicates in the packed and live representations are faulted separately.
        if name in ("reservation conditional", "reservation cleared", "line length",
                    "edit resumed", "edit call identity", "window finished"):
            assert production.count(a)==common.count(a)==2
        else:
            assert production.count(a)==common.count(a)==1,(name,a)
        mutant=b.join(common.rsplit(a,1)) if name=="window finished" else common.replace(a,b,1)
        cache=work/"targeted"/hashlib.sha256(bytes(root)).hexdigest()
        cache.mkdir(exist_ok=True, parents=True)
        key=hashlib.sha256(common_inputs()+mutant.encode()+Path("oracle/results.py").read_bytes()).hexdigest()
        signatures[name]=key
        receipt=cache/key
        if env.get("CL_RESUME","1")=="1" and receipt.exists():
            bad=json.loads(receipt.read_text())
            assert bad["failed"]>0 and bad["name"]==name and name not in mutations
            mutations[name]=bad["failed"]
            resumed.append(name)
            continue
        (work/"bad.lsrk").write_text(mutant)
        bad=run(laser,"test","bad.lsrk","--target=native64","--json",reject=True)
        assert bad["failed"]>0 and bad["failed"]+bad["passed"]==mutant.count("pub fn test_cl_")
        assert name not in mutations, name
        mutations[name]=bad["failed"]
        receipt.write_text(json.dumps(dict(name=name,failed=bad["failed"])))
        print(name,bad["failed"],file=sys.stderr)
    return mutations,resumed,signatures

if sys.argv[1:]==["targeted"]:
    rung="2"
    print(len(targeted()[0]))
    sys.exit()

base_versions={}
for directory in sorted(Path("vendor").rglob("base")):
    if not directory.is_dir() or directory.parent.name!="vendor":
        continue
    audit_log=run("python3","../../base/refresh.py",directory,cwd=root)
    for line in audit_log.replace(str(root)+"/","").splitlines():
        print(line,file=sys.stderr,flush=True)
        if "\t" in line:
            name,versions=line.split("\t")
            base_versions[name]=versions.split(",")
assert base_versions
(work/"cl.lsrk").write_text(production)
# The lane environment can lag the deployed binary. Check Update 2
# independently and retain both the supplied pin and executable hash.
probe = work/"undeclared.lsrk"
probe.write_text("pub fn probe(x: u32) -> u32:\n\treturn missing_call(x)\n")
out = subprocess.run([laser,"check",probe],capture_output=True,text=True)
assert out.returncode and "LSR0102" in out.stdout+out.stderr
commands[rung].append("laser check undeclared.lsrk (expect LSR0102)")
compiler = dict(environment=env["K_PIN"], sha256=hashlib.sha256(Path(shutil.which(laser)).read_bytes()).hexdigest())
proof = {}
for target in ("native64", "wasm32"):
    output = run(laser,"verify","cl.lsrk","--target="+target,"--lean")
    (work/(target+".verify")).write_text(output)
    ok,total = map(int,re.search(r"LEAN CHECKED .*? (\d+)/(\d+) sites Lean-certified", output).groups())
    proof[target] = {"approved":ok,"residual":total-ok}
run(laser,"build","cl.lsrk","--target=native64","--release","--lean","--emit-abi","abi","--static-lib","abi/libcl.a")
run(laser,"check","section.lsrk",cwd=root)
for module in ["line_types.lsrk","linemap.lsrk","size_types.lsrk","sizes.lsrk"]:
    shutil.copyfile(root/module, work/module)
run(laser,"build","linemap.lsrk","--owner","ClLines","--release","--lean","--emit-abi","abi","--static-lib","abi/liblines.a")
run(laser,"build","sizes.lsrk","--owner","ClSizes","--release","--lean","--emit-abi","abi","--static-lib","abi/libsizes.a")
rung = "2"
committed=(root/"oracle/vectors.txt").read_text()
vectors=committed
suite=production+"\n"+orphan_source()+join(["oracle/poll_replay.lsrk","oracle/undo_replay.lsrk","oracle/reservation_replay.lsrk","oracle/select_replay.lsrk","oracle/columns_replay.lsrk","oracle/text_replay.lsrk","oracle/turn_replay.lsrk","oracle/replay.lsrk"])
counts=collections.Counter()
for index,line in enumerate(vectors.splitlines()):
    words=list(map(int,line.split()))
    assert len(words)==3+words[1]+words[2] and max(words[1:3])<=1024
    counts[words[0]]+=1
    data=struct.pack("<"+"I"*len(words),*words)
    literal="".join(f"\\x{x:02x}" for x in data)
    case=f'\npub fn test_cl_{index}() -> bool:\n\tfacets fuel\n\treturn cl_case(b"{literal}")\n'
    suite+=case
suite+="\n"+inline_cases.line_cases()+"\n"+size_cases.cases()+"\n"+join(["oracle/section_replay.lsrk"])
unique_names(suite)
(work/"replay.lsrk").write_text(suite)
tests=run(laser,"test","replay.lsrk","--target=native64","--json")
assert tests["ok"] and len(tests["arms"])==3 and tests["passed"]>sum(counts.values())
run(laser,"build","replay.lsrk","--target=wasm32","--release","--lean","--wasm-ld-arg","-zstack-size=1048576","-o","replay.wasm")
wasm=int(run("node",root/"oracle/wasm.cjs","replay.wasm"))
assert wasm==tests["passed"]
if k_only:
    print(proof,tests,wasm)
    sys.exit()
rung = "1"
rustc = run("rustc","--version").strip()
dependency_check=run("python3","repro/check.py",cwd=root)
(work/"dependencies.log").write_text(dependency_check)

with (abi/"cl.rs").open("a") as binding:
    binding.write("\npub mod lines {\n"+(abi/"linemap.rs").read_text()+"\n}\n")
    binding.write((root/"oracle/adapter/line_binding.rs").read_text())
    binding.write("\npub mod sizes {\n"+(abi/"sizes.rs").read_text()+"\n}\n")
    binding.write((root/"oracle/adapter/size_binding.rs").read_text())
run("rustc","--edition","2021","-O","--crate-type","rlib","--crate-name","cl_abi","abi/cl.rs","-Lnative=abi","-lstatic=cl","-lstatic=lines","-lstatic=sizes","--out-dir","abi")
rung = "2"
if not ref.exists():
    shutil.copytree(rust,ref,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
crate = Path("engine/core-layout")
src = ref/crate/"src"
original = rust/crate/"src"
def put(path, data):
    if not path.exists() or path.read_text()!=data:
        path.write_text(data)
put(src/"templates.rs", (original/"templates.rs").read_text()+"""
pub fn reference(t: &[Track], rem: f32) -> (Vec<GridTrackSize>, Option<GridAutoRepeat>) {
    resolve_tracks(t, rem)
}
"""+join(["oracle/columns.rs"]))
fixture = (rust/crate/"tests/generated/mod.rs").read_text()
columns = re.search(r'let columns = (\[Track::Size.*?\]);', fixture)[1]
(src/"bin").mkdir(exist_ok=True)
put(src/"lib.rs",(original/"lib.rs").read_text()+"\npub use table::{group,placement,section_order};pub use leaf::{leaf_policy,size_driver};pub use modal::{scroll,interior};pub use inline::{font_index,line_history,line_driver};pub use undo::{trace,payload_trace};pub use observations::observation;pub use leaf::{select_case,option_case};pub use text_edit::{copy_trace,comparison,poll_trace};\n"+join(["oracle/turn.rs"]))
put(src/"table.rs",(original/"table.rs").read_text()+"\n"+join(["oracle/table.rs"]))
for module in ["inline","leaf","modal","terminal","observations","undo"]:
    name=module+".rs"
    access=join(["oracle/"+name])
    if module=="undo": access=join(["oracle/adapter/undo_codec.rs"])+access
    if module=="leaf": access+="\n"+join(["oracle/select.rs"])
    if module=="terminal":
        access=join(["oracle/adapter/terminal.rs"]).split("pub(crate) fn quantize")[0]+access
    put(src/name,(original/name).read_text()+"\n"+access)
put(src/"text_edit.rs",(original/"text_edit.rs").read_text()+"\n"+join(["oracle/text.rs"]))
wide=re.search(r"const WIDE: u32 = (\d+);",(rust/crate/"tests/turns/stage.rs").read_text())[1]
put(src/"bin/wide.in",wide)
sparse = (rust/crate/"tests/table_sparse_grid.rs").read_text()
cells = re.findall(r"let td\d = add_cell\(t, r(\d), (.*?), (.*?)\)\?;",sparse)
assert len(cells)==6 and sparse.count("for _ in 0..200")==2
def span(v):
    return 1 if v=="None" else int(v[5:-1])
put(src/"bin/sparse.in", str([4]+[x for r,c,h in cells for x in [int(r),span(c),span(h)]]))
put(src/"bin/columns.in",columns)
put(src/"bin/record.rs",join(["oracle/record.rs","oracle/generated.rs","oracle/geometry.rs","oracle/math.rs","oracle/text_cases.rs","oracle/turn_cases.rs","oracle/adapter/font.rs","oracle/adapter/tracks.rs"])+
    "\nuse exact_layout::{GridAutoRepeat,AuthoredPercentage};\n// "+hashlib.sha256(production.encode()).hexdigest()+"\n")
(src/"lib.rs").touch()  # The benchmark can share the target directory with another path copy.
recorder_jobs=["--jobs","1"] if env.get("CL_SERIAL_RECORDERS")=="1" else []
run("cargo","rustc",*recorder_jobs,"--offline","--locked","--release","-p","exact-core-layout","--bin","record",
    "--","--extern","cl_abi="+str(abi/"libcl_abi.rlib"),cwd=ref)
exe = Path(env["CARGO_TARGET_DIR"])/"release/record"
if bench:
    print(run(exe,"bench"),end="")
    sys.exit()
generated=json.loads(run(exe,"generated"))
assert generated['section_orders']==4096
assert generated['size_operations']==1_000_000
assert generated['line_operations']==1_000_000
assert generated["per_entry"]>=1_000_000 and generated["index_operations"]>=1_000_000
generated["entries"]=["cl_res_chunk","cl_label_chunk","cl_res_page","cl_compare_edit","cl_edit_poll","cl_copy_edit","cl_option_labels",
                      "cl_copy_window","cl_edit_window","cl_window_slots",
                      "cl_reservation_at","cl_reservation_write","cl_res_change"]
vectors = run(exe)
(work/"vectors.txt").write_text(vectors)
committed=(root/"oracle/vectors.txt").read_text()
def native_row(line):
    row=list(map(int,line.split()))
    if row[0]==8 and set(row[4:6])=={0,2147483648}:
        return bool(row[3]&65536)==(platform.machine() in ("x86_64","AMD64"))
    return True
# Inverting a signed zero maps -0 to the lower and +0 to the upper
# font bound. Check all four ordered input pairs against optimized Rust.
run("rustc","--edition","2021","-O",root/"oracle/zero.rs","-o","zero")
zero_rows=[list(map(int,row.split())) for row in run(work/"zero").splitlines()]
assert {(x,y) for x,y,_,_ in zero_rows}=={(x,y) for x in (0,1<<31) for y in (0,1<<31)}
checked=0
for line in committed.splitlines():
    row=list(map(int,line.split()))
    if row[:3]!=[8,15,3] or not native_row(line) or row[8:13]!=[24,1,0,0,0]: continue
    if row[13] not in (7,11,12) or row[14] not in (2,3): continue
    for x,y,lo,hi in zero_rows:
        if row[4:6]!=[x,y]: continue
        bits=lo if row[14]==2 else hi
        assert bits in (0,1<<31) and row[-2]==(0 if bits else 0x4c000000),row
        checked+=1
assert checked==24,checked
generated["zero_ties"]=zero_rows
(work/"generated.json").write_text(json.dumps(generated))
from compare import compare
compare("".join(line for line in committed.splitlines(True) if native_row(line)),vectors)
native_rows=len(vectors.splitlines())
(work/"bridge.json").unlink(missing_ok=True)
run("python3","oracle/integrate.py","bridge",cwd=root)
bridge=json.loads((work/"bridge.json").read_text())
assert bridge["compared"]==native_rows
inline_receipt=json.loads(run("python3","oracle/inline_cases.py",cwd=root))
# F11 is an equivalent mutation. Recheck it separately from the sampled sweep.
equiv=audit.suite("text_edit")
assert equiv.count("as_u64(mid)*%")==1
(work/"f11.lsrk").write_text(equiv.replace("as_u64(mid)*%","as_u64(mid)*"))
f11=run(laser,"test","f11.lsrk","--target=native64","--json")
assert f11["ok"] and f11["passed"]==equiv.count("pub fn test_cl_")
equiv=audit.suite("leaf/reservation")
assert equiv.count("bit<split")==1
(work/"n11.lsrk").write_text(equiv.replace("bit<split","bit<=split"))
n11=run(laser,"test","n11.lsrk","--target=native64","--json")
# One mutation test, one wasm build and at most two Cargo jobs.
pool=ThreadPoolExecutor(max_workers=2)
for result_file in ("integration.json","sweep.json","hand.done"):
    (work/result_file).unlink(missing_ok=True)
integration_run=pool.submit(subprocess.run,[sys.executable, "oracle/integrate.py"])
sweep_run=pool.submit(subprocess.run,[sys.executable, "oracle/sweep.py"])
mutations,resumed,signatures=targeted()
(work/"hand.done").touch()

result=dict(rust=env["EXACT3_PIN"],laser=env["K_PIN"],compiler=compiler,rustc=rustc,host=platform.platform(),
            k_sha256=hashlib.sha256(production.encode()).hexdigest(),
            rungs={"1":dict(commands=commands["1"],lean=proof,base=base_versions,dependencies=dependency_check.splitlines()),
                   "2":dict(commands=dict(collections.Counter(commands["2"])),vectors=counts,native_rows=native_rows,tests=tests,
                            wasm=wasm,inline=inline_receipt,generated=generated,adapter=bridge,replay_sha256=hashlib.sha256(suite.encode()).hexdigest(),
                            equivalent_F11=f11['passed'],equivalent_N11=n11['passed'],rejected_mutations=list(mutations),resumed_targeted=len(resumed),targeted_failures=mutations,
                            targeted_sha256=signatures),
                   "3":dict(commands=[],passed=0)})
pool.shutdown()
sweep_run.result().check_returncode()
sweep=json.loads((work/"sweep.json").read_text())
assert set(sweep["pins"].values())=={env["K_PIN"]}
assert len(sweep["commands"])+len(sweep["earlier_commands"])==len(sweep["counts"])
assert env.get("CL_RESUME","1")=="1" or not (sweep["reused"] or resumed)
result["rungs"]["2"]["kmutate"]=sweep
integration=json.loads((work/"integration.json").read_text())
assert integration["digest"]==result["k_sha256"]
stock=json.loads((work/"stock.json").read_text())
assert stock["rust"]==result["rust"] and stock["host"]==result["host"] and stock["rustc"]==rustc
matches={pkg: (integration["results"][pkg]==control) for pkg,control in stock["results"].items()}
(root/"oracle/stock.json").write_text(json.dumps(stock,indent=2)+"\n")
result["rungs"]["3"]=dict(command="python3 oracle/integrate.py",stock=stock,matched=matches,
                          packages=integration["results"], complete=False)
(root/"evidence.json").write_text(json.dumps(result,indent=2)+"\n")
print(tests,proof,counts,wasm,len(mutations))
assert all(matches.values()),matches
assert integration["results"]["select_build"]["exit"]==0
assert set(integration["results"]) == set(matches)|{"select_build"}
assert integration_run.result().returncode==int(any(v["exit"] for v in stock["results"].values()))
print("Stock and mixed outcomes match. Rung 3 remains open.")
