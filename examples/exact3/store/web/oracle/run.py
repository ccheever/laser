"""One reproducible join. No changes to the reference or the compiler."""
import csv
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path
from adapter.overlay import install
from bypass import ROWS, instrument, negative
import platform
import re
import shlex
import shutil
import subprocess as sp
import sys

lane = Path(os.environ["LANE_ROOT"])
d = lane / "scratch" / ("web-"+os.environ["K_PIN"][:8])
d.mkdir(exist_ok=True)
laser = os.environ["LASER"]
def current_pin():
    pin=Path(os.environ["KPORT"])/"compiler-pin"
    return pin.read_text().strip() if pin.exists() else os.environ["K_PIN"]

assert os.environ["K_PIN"]==current_pin()
assert os.environ["EXACT3_PIN"]=="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f"
exe = Path(os.environ["CARGO_TARGET_DIR"]) / "release"
bench = sys.argv[1:] == ["bench"]
assert bench or not sys.argv[1:]
rust = lane / "rust/store/web"
sources = ["vendor/api/" + n for n in ["utf8", "bytes", "api", "batch"]]
sources += ["vendor/files/utf8", "vendor/files/files", "types", "A/crc", "A/eight", "A/format", "A/header", "A/manifest", "A/layout", "A/slot", "A/heads", "A/work", "B/rows", "B/order", "C/manifest", "C/log", "C/frame", "C/replay", "D/index", "D/open", "D/points", "D/cache", "D/build", "D/pointers", "E/plan", "E/cut", "E/table", "E/parts", "E/tree", "E/edit", "F/segment", "F/group", "F/packet", "F/chain", "G/space", "G/files", "G/quota", "G/policy", "G/trigger", "H/batch", "H/scan", "H/leases", "H/commit", "K/policy", "J/budget", "J/spare", "I/cache", "I/window", "I/blocks", "H/open", "I/values", "I/chain", "J/write", "H/observe", "I/list", "J/clean", "J/slice", "J/hold", "J/relocate", "J/victim", "J/transfer", "J/walk", "J/walking", "J/registry", "J/jobpins", "H/clock", "H/recording", "H/requests", "G/retire", "I/charges", "I/levels", "I/relist", "J/append", "J/cleaning", "J/publish", "I/detached", "I/valuing", "D/cursor", "D/reader", "D/answers","D/block", "E/frames", "K/extent", "K/worker", "J/holder", "J/reserve", "G/maintenance", "G/rewrite", "G/seal", "G/turn", "I/fill", "I/query", "I/range"]
raw = "\n".join(Path(s + ".lsrk").read_text() for s in sources)
# K imports only sibling files. The published modules of shared/ sit
# beside every program this check writes, and each program imports, at
# its top, those of their names it uses.
IMPORT = re.compile(r'(?m)^from "(\w+)\.lsrk" import ([\w, ]+)\n')
imported = {}
for path in Path("shared").glob("*.lsrk"):
    if not path.stem.endswith("_tests"):
        shutil.copy(path, d / path.name)
for text in [raw] + [Path(p).read_text() for p in Path("oracle").glob("*.lsrk")]:
    for m in IMPORT.finditer(text):
        assert (d / (m[1] + ".lsrk")).exists(), m[0]
        imported.setdefault(m[1], set()).update(n.strip() for n in m[2].split(","))
def k_program(text):
    body = IMPORT.sub("", text)
    head = ""
    for module, names in sorted(imported.items()):
        used = sorted(n for n in names if re.search(r"\b" + n + r"\b", body))
        if used:
            head += f'from "{module}.lsrk" import {", ".join(used)}\n'
    return head + body
src = d / "web.lsrk"
src.write_text(k_program(raw))
proof = {"rust_pin": "fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
         "compiler_pin": os.environ["K_PIN"], "host": platform.platform(),
         "sources": sources, "sha256": hashlib.sha256(raw.encode()).hexdigest(),
         "rung1": {"commands":[]}, "rung2": {"commands":[]}, "wasm32": {"commands":[]},
         "rung3": {"commands":[], "passed":0}}
# The audit checkout can live anywhere relative to the Rust workspace.
harness=d/"harness"
shutil.copytree("oracle",harness,dirs_exist_ok=True,ignore=shutil.ignore_patterns("__pycache__"))
manifest=harness/"Cargo.toml"
manifest.write_text(manifest.read_text().replace("../../../../../../rust/store",str(lane/"rust/store")))
cargo = ["--offline", "--locked", "--release", "--manifest-path", manifest]
env = dict(os.environ, SW_INPUT=str(d/"input.rs"), SW_BINDINGS=str(d/"web.rs"))
random = (rust / "src/native/crc_tests.rs").read_text().split("fn random(",1)[1]
(d/"input.rs").write_text("fn random(" + random.split("\n}",1)[0] + "\n}\n")


# Compile the original crate-private codec source as an extra module.
# Public vectors always use the dependency. Never edit the reference.
private = d / "format"
private.mkdir(exist_ok=True)
for path,src_file in [(private/"mod.rs","format.rs"),(private/"native.rs","format/native.rs")]:
    path.unlink(missing_ok=True)
    path.symlink_to(rust / "src" / src_file)
later=(rust/"tests/checks/headers.rs").read_text().split("const LATER:",1)[1].split("];",1)[0]
(d/"private.rs").write_text(f'#[path="{private}/mod.rs"] mod format;\nconst LATER:{later}];\n')
heads=(rust/"src/native/heads_tests.rs").read_text()
(d/"heads.rs").write_text(heads[heads.index("const STORE"):heads.index("fn read(")])
layout=(rust/"tests/native_parts/layout.rs").read_text()
(d/"layout.rs").write_text(layout[layout.index("fn layout("):layout.index("#[test]")])
env.update(SW_PRIVATE=str(d/"private.rs"), SW_HEADS=str(d/"heads.rs"), SW_LAYOUT=str(d/"layout.rs"))


# Original run code, with access to private items for vector collection.
module=d/"run"
module.mkdir(exist_ok=True)
for path in (rust/"src/run").glob("*.rs"):
    link=module/path.name
    link.unlink(missing_ok=True)
    link.symlink_to(path)
pointer=(rust/"tests/checks/pointer_hits.rs").read_text()
(module/"pointer_fixture.rs").write_text(pointer[:pointer.index("#[test]")]+
    pointer[pointer.index("pub(crate) fn run()"):pointer.index("pub(crate) fn wrong_sum")])
(module/"mod.rs").write_text((rust/"src/run.rs").read_text()+
    '\nmod pointer_fixture;\ninclude!("'+str(Path("oracle/index.rs").resolve())+'");\n')
with (d/"private.rs").open("a") as f:
    f.write(f'#[path="{module}/mod.rs"] mod run;\n')
    f.write(f'#[path="{rust}/src/rows.rs"] mod rows;\nuse replay::Rows;\n')
    f.write('mod log { include!("'+str(rust/'src/log.rs')+'"); pub fn previous(h:&Head)->u32{h.previous} include!("'+str(Path("oracle/window.rs").resolve())+'"); }\nuse exact_store_web::OpenFailure;\n')
    f.write(f'#[path="{rust}/src/manifest.rs"] mod manifest;\n')
    f.write(f'#[path="{rust}/tests/checks/upgrade_fixture.rs"] mod fixture;\n')


original=(rust/"src/format.rs").read_text()
counts=original[original.index("thread_local! {"):original.index('#[cfg(feature = "observe")]\nfn scalar_span')]
counts=counts.replace('#[cfg(feature = "observe")]\n',"")
corrupt=original[original.index("    pub(crate) fn corrupt("):original.index("    pub(crate) fn update(")]
(d/"work.rs").write_text(counts+"\nuse format::Wide;\nimpl Wide {\n"+corrupt+"}\n")
env.update(SW_WORK=str(d/"work.rs"))


row_tests=(rust/"tests/checks/rows.rs").read_text()
(d/"random.rs").write_text(row_tests[row_tests.index("struct Random"):row_tests.index("fn slice(")])
env.update(SW_ROWS=str(d/"random.rs"))


model=(rust/"tests/native_parts/model.rs").read_text()
tables=(rust/"tests/native_parts/tables.rs").read_text()
page_reader=(rust/"src/native/parts/table.rs").read_text()
(d/"table.rs").write_text(model[model.index("pub(super) fn key("):model.index("/// A part of `rows`")]
    +model[model.index("pub(super) struct Random"):]
    +tables[tables.index("#[derive(Default)]"):tables.index("fn table(")]
    +tables[tables.index("fn parts(count:"):tables.index("#[test]\nfn a_lookup_reads")]
    +"struct Child { key:Vec<u8> }\n"
    +page_reader[page_reader.index("fn starting_child("):page_reader.index("struct Reader<")]+f'#[path="{rust}/src/native/parts/table.rs"] mod rawtable;\n')
meter=(rust/"tests/checks/parts.rs").read_text()
main=Path("oracle/main.rs").read_text()
(d/"table_private.rs").write_text(f'#[path="{private}/mod.rs"] mod format;\n'+
    'mod checks { use std::cell::Cell;\n'+
    meter[meter.index("thread_local! {\n    /// The bytes of blocks"):meter.index("static SUMMED:")+meter[meter.index("static SUMMED:"):].index("\n}")+2]+
    meter[meter.index("pub(crate) fn summed("):meter.index("mod burst;")]+'}\n'+
    main[main.index("fn literal("):main.index("fn crc()")])
env.update(SW_TABLE=str(d/"table.rs"),SW_TABLE_PRIVATE=str(d/"table_private.rs"))


native=(rust/"src/native/mod.rs").read_text()
group_cases=(rust/"src/native/group_tests.rs").read_text()
(d/"group.rs").write_text(native[native.index("fn version_of("):native.index("/// CRC-32 under the reflected")]+
    'mod original { include!("'+str(rust/'src/native/group.rs')+'");\n'
    'pub(super) fn read(b:&[u8],start:usize) -> Option<([u8;8],u64,usize,Option<usize>,usize,Vec<u8>)> {\n'
    'let id=super::ids(0); let p=packet(b,&Ids{store:id.store,file:id.file,session:id.session},Chain::Sound,start)?; Some((p.tag,p.session,p.origin,p.logical,p.end,p.data))\n}'
    +group_cases[group_cases.index("fn ids("):group_cases.index("/// O2 sessions")]+
    'pub(super) fn history()->Vec<u8>{stale()}\n}\n'
    +group_cases[group_cases.index("fn ids("):group_cases.index("/// Session A's copied")]+
    group_cases[group_cases.index("fn frozen_inside_a_group("):group_cases.index("/// Both segments are read")])
env.update(SW_GROUP=str(d/"group.rs"))


# Compile the original store as a private module tree. The recorder
# lives inside space.rs so it can observe quota state after refusal.
space=d/"quota"
space.mkdir(exist_ok=True)
for path in (rust/"src").iterdir():
    if path.name in ("lib.rs","space.rs","maintenance.rs","run.rs","native"):
        continue
    link=space/path.name
    link.unlink(missing_ok=True)
    link.symlink_to(path)
native=space/"native"
if native.is_symlink():
    native.unlink()
shutil.copytree(rust/"src/native",native,dirs_exist_ok=True)
# Enable the counters in the private block recorder as in the
# observed library. The reference algorithms are unchanged.
block_file=native/"runs/blocks.rs"
block_file.write_text(block_file.read_text().replace('feature = "observe"','all()'))
# Replay the two observer methods with their original counter
# definitions without enabling the other development-only seeds.
original_counts=(rust/"src/native/runs/mod.rs").read_text()
start=original_counts.index("pub struct Counts {")
counts=original_counts[start:original_counts.index("\n}",start)+2]
original_clean=(rust/"src/native/runs/clean.rs").read_text()
start=original_clean.index("    fn note_copy(")
methods=original_clean[start:original_clean.index("\n}",start)].replace('feature = "observe"','all()')
original_list=(rust/"src/native/runs/list.rs").read_text()
start=original_list.index("    pub(crate) fn count_list(")
methods+="\n"+original_list[start:original_list.index("\n    }",start)+6].replace('feature = "observe"','all()')
# Expose the original in-place seed to the fixture without
# selecting it during any other publication.
list_file=native/"runs/list.rs"
list_file.write_text(original_list.replace('#[cfg(any(test, feature = "observe"))]\n    fn in_place', 'fn in_place'))
(space/"clean_meter.rs").write_text("#[derive(Default,Copy,Clone)]\n"+counts+
    "\nstruct Meter {counts:std::cell::Cell<Counts>}\nimpl Meter {\n"+methods+"\n}\n")
env.update(SW_CLEAN_METER=str(space/"clean_meter.rs"))
# The private merge recorder supplies a forwarding Table that
# records the edits and invokes the original Table::rewrite.
slice_file=native/"runs/slice.rs"
slice_file.write_text(slice_file.read_text().replace("use super::super::parts::table::Table;", ""))
for mod,observer in [("mod","native_vectors"),("spare","spare_vectors"),("slice","slice_vectors"),("read","window_vectors"),("blocks","block_vectors"),("values","value_vectors"),("read/chain","walk_vectors"),("list","list_vectors"),("clean","clean_vectors"),("hold","hold_vectors"),("relocate","movement_vectors"),("walk","merge_vectors"),("budget","job_vectors"),("write","append_vectors")]:
    with (native/"runs"/(mod+".rs")).open("a") as f:
        f.write('\ninclude!("'+str(Path("oracle",observer+".rs").resolve())+'");\n')
for name in ["maintenance.rs","run.rs"]:
    target=space/name
    target.unlink(missing_ok=True)
    suffix='include!("'+str(Path("oracle/policy_vectors.rs").resolve())+'");'
    if name=="run.rs":
        suffix="pub(crate) fn limit(run:&Run)->usize{run.cache.borrow().limit}"
        suffix+='\npub(crate) mod block_fixture { include!("'+str(module/"pointer_fixture.rs")+'"); }'
    body=(rust/"src"/name).read_text()
    if name=="maintenance.rs":
        body=body.replace('#[cfg(feature = "observe")]\n    fn observe_job','fn observe_job')
        suffix+='\nuse crate::observe::write as meter;'
    target.write_text(body+"\n"+suffix+"\n")
(space/"space.rs").write_text((rust/"src/space.rs").read_text()+
    '\ninclude!("'+str(Path("oracle/space_vectors.rs").resolve())+'");\n')
(space/"lib.rs").write_text((rust/"src/lib.rs").read_text().split("#![deny(unsafe_code)]",1)[1])
# Redirect the observer's time dependency to a deterministic host.
obs=space/"observers"
obs.mkdir(exist_ok=True)
for path,out in [("observe.rs","mod.rs"),("observe/write.rs","write.rs")]:
    (obs/out).write_text((rust/"src"/path).read_text()+"\nuse crate::meter as std;\n")
# Enable the observation counters solely for the private codec copy.
codec=obs/"codec"
codec.mkdir(exist_ok=True)
for path,out in [("format.rs","mod.rs"),("format/native.rs","native.rs")]:
    body=(rust/"src"/path).read_text().replace('feature = "observe"','all()')
    (codec/out).write_text(body)
with (space/"lib.rs").open("a") as f:
    f.write('\n#[path="observers/codec/mod.rs"] mod observed_format;\n')
    f.write('\n#[path="observers/mod.rs"] mod observe;\n')
    f.write('#[path="'+str(Path("oracle/meter.rs").resolve())+'"] mod meter;\n')
cache=(rust/"tests/native_parts/cache.rs").read_text()
(space/"cache.rs").write_text(cache[cache.index("fn page("):cache.index("#[test]")]+
    cache[cache.index("fn small_page("):cache.index("#[test]",cache.index("fn small_page("))])
env.update(SW_PINS=str(space/"cache.rs"))
room=(rust/"tests/checks/room.rs").read_text()
(space/"room.rs").write_text(room[room.index("fn put("):room.index("/// What one history")])
env.update(SW_QUOTA=str(space/"lib.rs"),SW_ROOM=str(space/"room.rs"))

def run(section, *args, **kwargs):
    cmd = shlex.join(list(map(str, args))).replace(laser, "$LASER").replace(str(lane), "$LANE_ROOT")
    proof[section]["commands"].append(cmd)
    p = sp.run(args, text=True, capture_output=True, env=env, **kwargs)
    if p.returncode:
        raise RuntimeError(cmd + "\n" + p.stderr + p.stdout)
    return p.stdout


def build():
    run("rung1",laser,"build",src,"--target=native64","--release","--lean",
        "--emit-abi",d,"--static-lib",d/"libweb.a")


def verify(target, section):
    p=json.loads(run(section,laser,"verify",src,"--lean","--target="+target,"--json"))
    assert p["ok"] and p["lean_certify_ok"]
    approved=p["lean_approved_sites"]
    proof[section].update(approved=approved,residual=p["lean_total_sites"]-approved,
                          fully_discharged=p["verified_fns"],functions=p["total_fns"])
    print(target,approved,"approved of",p["lean_total_sites"],flush=True)


def slice_for_mutation(program,cases):
    # Keep every data declaration and the transitive callees of this suite.
    # This avoids generating unrelated exported C entry points per seed.
    chunks=re.split(r"(?m)(?=^(?:@export_abi\n)?(?:pub )?fn |^(?:const|record|sum) )",
                    program.replace("@export_abi\n",""))
    need=set(re.findall(r"\b(\w+)\(",cases))
    # Resolve forward references too. The joined writer and slice
    # cursors can share a page map declared later in the program.
    decl=re.compile(r"(?:pub )?fn (\w+)")
    items=[(decl.match(chunk),chunk) for chunk in chunks]
    bodies={m[1]:body for m,body in items if m}
    pending=list(need)
    while pending:
        body=bodies.get(pending.pop(),"")
        for name in re.findall(r"\b(\w+)\(",body):
            if name not in need:
                need.add(name)
                pending.append(name)
    return "".join(body for m,body in items if not m or m[1] in need)+cases


def inventory():
    from coverage_rows import coverage_rows
    rows=coverage_rows()
    expected={str(p.relative_to(lane/"rust")):len(p.read_bytes().split(b"\n"))
              for p in rust.rglob("*.rs")}
    assert len(rows)==len(expected)==97 and sum(expected.values())==44322
    assert {r["rust_path"]:int(r["rust_lines"]) for r in rows}==expected
    for r in rows:
        assert r["kind"] in {"src","build","test"}
        assert r["status"] in {"partial","complete","replayed","untouched","adapter"}
        assert (r["status"]=="untouched")== (r["rung"]=="0")
        assert (r["rung"]=="0")== (not r["k_paths"])
        assert all(path.endswith(".lsrk") and (path[:-5] in sources or
                   path.startswith("shared/") and Path(path).exists()) for path in r["k_paths"].split())

    assert {row for row,_,_ in ROWS}<={r["rust_path"] for r in rows if r["status"]=="complete"}
    assert hashlib.sha256(Path("types.lsrk").read_bytes()).hexdigest()=="f879e2c7bc63d32df48346597f1b929fcbd70afaa0f6ae7f084ef556ab8e73b1"
    for path in Path(".").rglob("*.lsrk"):
        assert len(path.read_text().splitlines())<=1500,path
    proof["inventory"]={"rust_files":len(rows),"rust_lines":sum(expected.values())}


def table_inputs():
    output=run("rung2","cargo","test",*cargo,"--features","monitor","--lib","--","--nocapture")
    assert "1 passed; 0 failed" in output
    return output.split("BEGIN_TABLE_INPUTS\n",1)[1].split("END_TABLE_INPUTS",1)[0]


def generated():
    first=(d/"private.rs").read_text().splitlines()[0]
    projections=Path("oracle/adapter/slot.rs").read_text().split("fn decode_slots(")[0]
    (d/"format.rs").write_text(first+"\nuse exact_store_web::native::{Slot,runs,parts};\n"+projections)
    from adapter.observe import observers
    meters=d/"meters.rs"
    time=Path("oracle/meter.rs").read_text().split("pub fn cases()")[0]
    meters.write_text("pub mod meter {\n"+time+"}\n")
    for name in ["original","forwarded"]:
        target=d/name
        (target/"observe").mkdir(parents=True,exist_ok=True)
        for file in ["observe.rs","observe/write.rs"]:
            shutil.copyfile(rust/"src"/file,target/file)
        if name=="forwarded":
            observers(target)
        for file in ["observe.rs","observe/write.rs"]:
            path=target/file
            path.write_text(path.read_text().replace("pub mod write;",f'#[path="{target}/observe/write.rs"] pub mod write;').replace("use std::","use ::std::").replace(
                "use ::std::{cell::Cell, time::Instant};","use ::std::cell::Cell; use crate::clock_trace::meter::time::Instant;").replace(
                "use ::std::{cell::RefCell, collections::BTreeMap, time::Instant};","use ::std::{cell::RefCell, collections::BTreeMap}; use crate::clock_trace::meter::time::Instant;"))
        with meters.open("a") as out:
            out.write(f'#[path="{target}/observe.rs"] pub mod {name};\n')
    env.update(SW_FORMAT=str(d/"format.rs"),SW_METERS=str(meters))
    run("rung2","cargo","rustc",*cargo,"--bin","web-generate","--","-Lnative="+str(d),"-lstatic=web")
    seed,passed=map(int,run("rung2",exe/"web-generate").split())
    assert passed>=1_000_000
    proof["rung2"]["generated"]={"seed":seed,"trials":passed,
        "scope":"Optimized native. Deterministic profiling trace plus format entries, headers, selectors, run files, manifests, roots, heads, inline and overflow layouts and split IEEE and Castagnoli checksums."}
    print("Generated",passed,flush=True)


def make_vectors():
    """Every vector: harvested Rust cases, table inputs and traced walks."""
    run("rung2","cargo","build",*cargo,"--features","monitor","--bin","web-vectors")
    run("rung2","cargo","build",*cargo,"--bin","web-space")
    extra=run("rung2",exe/"web-space")
    helpers,marker,cases=extra.partition("@export_abi")
    assert marker and cases
    vectors=helpers+"\n"+run("rung2",exe/"web-vectors")+"\n"+table_inputs()+"\n"+marker+cases
    # The walk's turns come from the reference running its native dependent's tests.
    from walking_record import traced_tree, walk_vectors, stop_vectors
    traced=traced_tree(lane,d)
    walks,stops=d/"walk_traces.txt",d/"walk_stops.txt"
    for path in (walks,stops):
        path.unlink(missing_ok=True)
    env.update(EXACT_WALK_TRACE=str(walks),EXACT_WALK_STOPS=str(stops))
    log=run("rung2","cargo","test","--offline","--locked","--release","-p","exact-store-file-host",
            "--","--test-threads=2",cwd=traced)
    del env["EXACT_WALK_TRACE"],env["EXACT_WALK_STOPS"]
    assert "FAILED" not in log and "test result: ok." in log
    walked=walks.read_text().split()
    proof["rung2"]["walk_traces"]={"source":"exact-store-file-host tests on the traced reference",
        "walks":len(walked),"distinct":len(set(walked)),
        "reference_passed":sum(int(n) for n in re.findall(r"test result: ok. (\d+) passed",log))}
    vectors+=walk_vectors(walks.read_text())+stop_vectors(stops.read_text())
    return vectors


def check():
    inventory()
    proof["rustc"]=run("rung2","rustc","--version").strip()
    vectors=make_vectors()
    tests=d/"replay.lsrk"
    (d/"vectors.lsrk").write_text(vectors)
    tests.write_text(k_program(raw+"\n"+vectors))
    program=re.sub(r'//.*|b"[^"]*"','',tests.read_text())
    calls=set(re.findall(r'(?<![.\w])(\w+)\(',program))
    defined=set(re.findall(r'(?:fn|record|sum) (\w+)',program))|{n for names in imported.values() for n in names}
    unknown=calls-defined-{"as_u8","as_u32","as_u64","fixed_new"}
    assert not unknown,unknown
    names=re.findall(r"(?m)^(?:pub )?(?:fn|const|record|sum|owner) (\w+)",program)
    assert len(set(names))==len(names),[n for n in set(names) if names.count(n)>1]
    methods=set(re.findall(r"\.(\w+)\(",program))
    assert methods<={"take","take_mut","tail","tail_mut","as_slice","as_mut_slice",
                     "read_u16_le","read_u32_le","at"},methods
    proof["rung1"]["named_calls_checked"]=len(calls)
    count=vectors.count("pub fn test_sw_")
    result=json.loads(run("rung2",laser,"test",tests,"--json"))
    assert result["ok"] and result["passed"]==count>0
    assert set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    info=proof["rung2"]
    info["suite_counts"]={name:vectors.count("pub fn test_sw_"+name+"_")
                          for name in sorted(set(re.findall(r"pub fn test_sw_(\w+)_\d+",vectors)))}
    info.update(tests=count,arms=result["arms"],vectors_sha256=hashlib.sha256(vectors.encode()).hexdigest(),rejected=[])
    print("Three arms",count,flush=True)
    verify("native64","rung1")
    build()
    generated()
    verify("wasm32","wasm32")
    run("wasm32",laser,"build",tests,"--target=wasm32","--release","--lean",
        "--wasm-ld-arg","-zstack-size=1048576","-o",d/"web.wasm")
    wasm=int(run("wasm32","node","oracle/wasm.js",d/"web.wasm"))
    assert wasm==count
    proof["wasm32"]["passed"]=wasm
    print("Wasm",wasm,flush=True)
    seeds=list(csv.reader(Path("oracle/mutations.tsv").read_text().splitlines(),delimiter="\t"))
    assert len({name for _,name,_,_ in seeds})==len(seeds)
    def mutation(seed):
        suite,name,old,new=seed
        assert old in raw,old
        cases=[t for t in vectors.split("@export_abi") if "pub fn test_sw_"+suite+"_" in t]
        assert cases,suite
        mutant=d/(name+".lsrk")
        subset=slice_for_mutation(raw+"\n"+vectors.partition("@export_abi")[0],"".join("@export_abi"+t for t in cases))
        assert old in subset,(name,old)
        mutant.write_text(k_program(subset.replace(old,new,1)))
        # Separate programs and cache entries. Keep the two workers
        # independent and publish the results in the manifest order.
        args=[laser,"test",mutant,"--json"]
        p=sp.run(args,text=True,capture_output=True,env=env)
        if p.returncode==0:
            raise RuntimeError(f"mutation {name} survived\n"+p.stdout+p.stderr)
        m=json.loads(p.stdout)
        assert m["failed"]>0 and not m["ok"],(name,m)
        return name,m["failed"],shlex.join(list(map(str,args))).replace(laser,"$LASER").replace(str(lane),"$LANE_ROOT")
    with ThreadPoolExecutor(max_workers=2) as workers:
        for name,failed,cmd in workers.map(mutation,seeds):
            info["commands"].append(cmd)
            info["rejected"].append({"name":name,"failed":failed})
            print("Rejected",name,failed,flush=True)
    assert src.read_text()==k_program(raw) and tests.read_text()==k_program(raw+"\n"+vectors)
    env.update(SW_LIB=str(d))
    entries=instrument(d,env)
    tree=install(lane,d)
    for path in list(rust.glob("tests/**/*.rs"))+list(rust.glob("src/**/*tests.rs")):
        assert path.read_bytes()==(tree/"store/web"/path.relative_to(rust)).read_bytes()
    dependent=lane/"rust/store/web-host"
    for path in dependent.rglob("*.rs"):
        assert path.read_bytes()==(tree/"store/web-host"/path.relative_to(dependent)).read_bytes()
    info=proof["rung3"]
    info.update(workspace=f"$LANE_ROOT/scratch/{d.name}/overlay",adapter="oracle/adapter",
                scope="Walk call sequencing, pending rows and stop decisions, native point lookup and delete probes, batch pointer windows, detached read order, native range open and held range accounting, relocation victim choice, relocation charge and plan projection, relocated row copies, range cursors, forward budgets, block I/O, point answers, index paths and block construction, grouped table reads and edit frames, extent checks and deferred file counting, native point requests and maintenance dispatch, held-job scheduling, reservations and root sync, allowance rechecks, pruning and maintenance steps, rewrite slices and row selection, freeze and run publication, writer and maintenance refusal transitions, cleaning page reachability and shared copies, native part loading and read retries, slice rewrite decisions, detached value reads, writes and credits, cleaning turns, publication and list page accounting, multipart checksums, block charges and promotion, list read and rebuild, append placement, exclusive clock, driver and job profiles, point batch requests, inventory filtering, job pin hash and pending page stack, read completion, staging registry, native list fullness, held write queue, value relocation, component merge, cleaning choices and merge slices, run-file list pages and packing, observer span counters, detached pointers and extent plans, listed part walks, writer statistics, directory admission and publication, destruction, native block hash and eviction, decoded-page cache, read windows, staging, job policy, call budgets, directory leases, epoch fencing, file requests, commit decisions, append publication, read batch compaction, heap order, bounded scan merging, quota, inventory, job selection, freeze and replay triggers, run index decoding, filters, open, cache, index builder, point batches and native pointer rows, native group framing, copies, settlement, packet and chain replay, part planning, cutting, queued output, page traversal and rewrite, family storage, rows, manifest I/O loop, log validation, head, initialization, repair, framing, codecs, options and native slot selection. Other paths remain Rust.")
    log=run("rung3","cargo","test","--offline","--locked","--release","-p",
            "exact-store-web","-p","exact-store-web-host","--","--test-threads=2",cwd=tree)
    (d/"integrated.log").write_text(log)
    results=re.findall(r"test result: ok. (\d+) passed; 0 failed; (\d+) ignored",log)
    assert len(results)==4 and all(int(n)>0 for n,_ in results[:3]),results
    info["targets"]={k:dict(passed=int(n),ignored=int(i)) for k,(n,i) in
                     zip(["store","allocations","web_host","docs"],results)}
    info["passed"]=sum(int(n) for n,_ in results)
    # The native store runs end to end only in the file host's tests.
    native_host=lane/"rust/store/file-host"
    for path in native_host.rglob("*.rs"):
        assert path.read_bytes()==(tree/"store/file-host"/path.relative_to(native_host)).read_bytes()
    host=run("rung3","cargo","test","--offline","--locked","--release","-p","exact-store-file-host",
             "--","--test-threads=2",cwd=tree)
    (d/"file_host.log").write_text(host)
    hosts=re.findall(r"test result: ok. (\d+) passed; 0 failed; (\d+) ignored",host)
    assert hosts and "FAILED" not in host,host[-3000:]
    info["targets"]["file_host"]=dict(passed=sum(int(n) for n,_ in hosts),
        ignored=sum(int(i) for _,i in hosts),binaries=len(hosts))
    info["passed"]+=info["targets"]["file_host"]["passed"]
    assert src.read_text()==k_program(raw) and tests.read_text()==k_program(raw+"\n"+vectors)
    info["negative_control"]=negative(tree,d,env,entries)
    print("Integrated",info["targets"],flush=True)


if bench:
    build()
    run("rung1","cargo","rustc",*cargo,"--bin","web-bench","--","-Lnative="+str(d),"-lstatic=web")
    # Use a fresh child to exclude compiler memory from the process peak.
    data=run("rung1","python3","-c",
        "import resource, subprocess, sys; subprocess.run(sys.argv[1:], check=True); "
        "print('combined_maxrss_KiB',resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss//(1024 if sys.platform=='darwin' else 1))",exe/"web-bench")
    print(data,end="")
else:
    path=d/"evidence.next.json"
    check()
    assert proof["compiler_pin"]==current_pin()
    path.write_text(json.dumps(proof,indent=2)+"\n")
