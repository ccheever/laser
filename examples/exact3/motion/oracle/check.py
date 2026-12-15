"""Only exercise isolated copies of the two Rust packages and their closure."""
import csv
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import struct
import subprocess
import sys
from fixtures import fixture, declarations
import gzip

lane = Path(os.environ["LANE_ROOT"])
rust = Path(os.environ.get("MOTION_RUST", lane / "rust"))
workdir = "motion-bench" if sys.argv[1:] == ["bench"] else "motion"
d = lane / "scratch" / workdir
target = Path(os.environ["CARGO_TARGET_DIR"]) / workdir
laser = os.environ["LASER"]
pin = Path(os.environ["KPORT"]) / "compiler-pin"
abi = d / "abi"
oracle = Path("oracle")
adapt = oracle / "adapter"
entries = ["velocity","word","easing","math","spring","uikit","property","color_css","color","path","transition","parse","animation","animation_schedule","animation_parse","engine_slots","engine_links","engine","engine_first_frame","engine_schedule","engine_clock","engine_animate","engine_timeline","engine_path","engine_played","engine_hold","gesture_mod","gesture_types","gesture_commit","gesture_program","gesture_dsl","gesture_script","gesture_arena_mod","gesture_arena_step","gesture_reorder_helpers","gesture_reorder_a11y","gesture_reorder_mod","gesture_runtime"]
module_paths = {k:k.replace("_","/")+".rs" for k in entries}
module_paths["engine_first_frame"]="engine/first_frame.rs"
color_math = ["vendor/color/"+f for f in ("common","math","trig")]
color = ["vendor/color/"+Path(f).stem for f in Path("vendor/color/join").read_text().split()]
num = ["vendor/num/"+f for f in ("records","decimal","writer","lib","digits","text","utf8")]
arms = ["native-o3", "native-asan-ubsan", "pilot"]
bench = sys.argv[1:] == ["bench"]
resume = sys.argv[1:] == ["resume"]
assert bench or resume or not sys.argv[1:]
report = {
    "rust_pin": os.environ["EXACT3_PIN"],
    "compiler_pin": os.environ["K_PIN"],
    "host": platform.platform(), "command": "./check.sh" + (" bench" if bench else " resume" if resume else ""),
    "rung1": {}, "rung2": {}, "rung3": {}, "wasm32": {}, "setup": {},
    "crate_rung3": False, "failures": []
}
stage = report["setup"]


def call(*args, env=None, reject=False):
    cmd = shlex.join(list(map(str, args))).replace(laser, "$LASER").replace(str(lane), "$LANE_ROOT")
    if env:
        cmd = " ".join(k+"="+v.replace(str(lane), "$LANE_ROOT") for k, v in env.items())+" "+cmd
    stage.setdefault("commands", []).append(cmd)
    p = subprocess.run(args, env=dict(os.environ, **(env or {})), text=True,
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if bool(p.returncode) != reject:
        raise RuntimeError(f"{cmd} exited {p.returncode}\n{p.stdout}")
    return p.stdout


def cargo(folder, action, *args, env=None):
    return call("cargo", action, "--locked", "--offline", "--manifest-path",
                d/folder/"Cargo.toml", "--target-dir", target/folder, *args, env=env)


def workspace(name):
    # Exclude unrelated workspace members with uncached Git dependencies.
    base = d / name
    if base.exists():
        shutil.rmtree(base)
    manifest = (rust / "Cargo.toml").read_text()
    members = ["motion", "color", "num", "web/motion"]
    for member in members:
        shutil.copytree(rust / member, base / member)
    toml = '[workspace]\nresolver="2"\nmembers='+json.dumps(members)+'\n'
    for section in ["workspace.package", "profile.release"]:
        toml += "["+section+"]"+manifest.split("["+section+"]")[1].split("\n\n")[0]+"\n"
    (base/"Cargo.toml").write_text(toml)
    shutil.copy(oracle/"Cargo.lock", base)
    return base


def totals(log):
    groups = re.findall(r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored; .*? (\d+) filtered out", log)
    assert groups and all(a == "0" and b == "0" for _,a,b in groups), log
    return sum(int(x) for x,_,_ in groups)


def suites(folder, env=None):
    results = {}
    for package in ("exact-motion","exact-web-motion"):
        log = cargo(folder, "test", "-p", package, "--", "--test-threads=4", env=env)
        (d/(folder+"-"+package+".log")).write_text(log)
        results[package] = totals(log)
        assert results[package] > 0, log
    print(folder, results, flush=True)
    return results


def stock_libraries():
    log=cargo("stock","build","-p","exact-motion","--message-format=json")
    libs={}
    for line in log.splitlines():
        if line.startswith("{"):
            item=json.loads(line)
            if item.get("reason")=="compiler-artifact":
                for filename in item["filenames"]:
                    if filename.endswith(".rlib"):
                        libs[item["target"]["name"]]=Path(filename)
    assert set(libs)=={"exact_num","libm","exact_color","exact_motion"}, libs
    return libs


def dependencies(libs):
    flags=["--extern", "stock="+str(libs["exact_motion"])]
    for path in sorted({p.parent for name,p in libs.items() if name!="exact_motion"}):
        flags.extend(["-L","dependency="+str(path)])
    return flags


def internal_cases():
    path=workspace("private")/"motion/src/engine/slots.rs"
    with path.open("a") as out:
        out.write("\n"+(oracle/"engine_slots.rs").read_text())
    log=cargo("private","test","--lib","-p","exact-motion","slot_observer::capture","--","--nocapture","--test-threads=1")
    rows=re.findall(r"SLOT ([a-f0-9]{52})",log)
    assert len(rows)==15904 and "1 passed; 0 failed" in log, (len(rows),log[-500:])
    return "\n".join(rows)+"\n"


def engine_cases():
    root=workspace("observe")/"motion"
    path=root/"src/engine.rs"
    test=root/"tests/it"
    main=(test/"main.rs").read_text()
    cases=main[main.index("pub fn keyframed"):]
    for case in ("engine","height","culling_and_cause","presence"):
        code=(test/(case+".rs")).read_text().replace("exact_motion::","crate::").replace("use crate::keyframed;","use super::keyframed;")
        for method in ["observe","observe_with_cause","advance","snap","observe_settled"]:
            code=code.replace("."+method+"(",".capture_"+method+"(")
        cases+="\nmod case_"+case+"{\n"+code+"\n}\n"
    with path.open("a") as out:
        out.write("\n"+(oracle/"engine_rows.rs").read_text()+"\n")
        out.write('include!("../engine_probe.rs");\n')
    (root/"engine_probe.rs").write_text((oracle/"engine.rs").read_text().replace("// CASES",cases))
    log=cargo("observe","test","--lib","-p","exact-motion","engine_probe::","--","--nocapture","--test-threads=1")
    rows=re.findall(r"ENGINE ([a-f0-9]+)",log)
    assert "39 passed; 0 failed" in log and len(rows)>500,(len(rows),log[-360:])
    return "\n".join(rows)+"\n"


def vectors(entry, lib):
    if entry=="engine_slots":
        raw=internal_cases()
    elif entry.startswith("gesture_"):
        import importlib
        probe=importlib.import_module(entry).probe
        raw=probe(workspace(entry)/"motion",cargo)
    elif entry=="engine_hold":
        from holds import probe
        raw=probe(workspace("holds")/"motion",cargo)
    elif entry=="engine_played":
        from tracks import probe
        raw=probe(workspace("tracks")/"motion",cargo)
    elif entry=="engine_animate":
        from players import probe
        raw=probe(workspace("players")/"motion",cargo)
    elif entry=="engine_clock":
        from playback import probe
        raw=probe(workspace("playback")/"motion",cargo)
    elif entry=="engine":
        raw=engine_cases()
    else:
        fixture(d, entry)
        if entry in ("animation","animation_parse"): shutil.copy(oracle/"anim_rows.rs",d)
        src=shutil.copy(oracle/(entry+".rs"),d)
        extras=[]
        if entry in ["spring","uikit"]:
            libm = lib["libm"]
            extras=["--extern","libm="+str(libm)]
        call("rustc","--edition=2021",src,*extras,*dependencies(lib),"-o",d/("harvest_"+entry))
        raw = call(d/("harvest_"+entry))
    packed=oracle/(entry+".bin.gz")
    if packed.exists():
        assert raw and bytes.fromhex(raw)==gzip.decompress(packed.read_bytes()), "vector drift in "+entry
    else:
        assert raw and raw==(oracle/(entry+".txt")).read_text(), "vector drift in "+entry
    stage["vectors"][entry]=len(raw.splitlines())
    data = "".join("\\x%02x"%b for b in bytes.fromhex(raw))
    return 'const MOTION_'+entry.upper()+'_VECTORS: Slice[u8]=b"'+data+'"\n'+(oracle/(entry+".lsrk")).read_text()


def harvest():
    lib=stock_libraries()
    shutil.copy(oracle/"velocity.rs", d)
    shutil.copy(rust/"motion/tests/it/engine.rs", d)
    call("rustc","--edition=2021","--test",d/"velocity.rs",*dependencies(lib),
         "-o",d/"harvest")
    log = call(d/"harvest","--nocapture","--test-threads=1")
    assert totals(log) == 22
    rows = re.findall(r"VECTOR (.*)",log)
    assert len(rows)==171 and "\n".join(rows)+"\n" == (oracle/"velocity.txt").read_text()
    raw = b"".join(struct.pack("<9Q",*(int(s,16) for s in row.split())) for row in rows)
    data = "".join("\\x%02x"%b for b in raw)
    stage["harvest_tests"] = 22
    stage["vectors"] = {"velocity":len(rows)}
    tests = 'const MOTION_VELOCITY_VECTORS: Slice[u8]=b"'+data+'"\n'+(oracle/"velocity.lsrk").read_text()


    return {"velocity":tests, **{entry:vectors(entry,lib) for entry in entries[1:] if entry not in ("color_css","animation_schedule","engine_first_frame","engine_schedule","engine_timeline","engine_path","gesture_mod","gesture_arena_step","gesture_reorder_a11y","gesture_reorder_helpers")}}


def verify(src, arch):
    v = json.loads(call(laser,"verify",src,"--target="+arch,"--lean","--json"))
    assert v["ok"] and v["lean_certify_ok"] and v["verification_mode"]=="lean4",v
    a, n = v["lean_approved_sites"],v["lean_total_sites"]
    stage[arch] = dict(approved=a, residual=n-a, functions=v["total_fns"], fully_verified=v["verified_fns"])




def source(files):
    return "\n".join(Path(f+".lsrk").read_text() for f in files)+"\n"


def build():
    src = d/"motion.lsrk"
    files=[Path(name).with_suffix("").as_posix() for name in Path("join").read_text().splitlines()]
    assert files==["vendor/base/text"]+num+color+["types","wasm_runtime","engine_index"]+entries
    seen={}
    for name in files:
        for item in re.findall(r"^(?:pub )?(?:fn|sum|record|const) (\w+)",source([name]),re.M):
            assert item not in seen, (item,seen.get(item),name)
            seen[item]=name
    for entry,label,before,after in csv.reader((oracle/"mutations.tsv").read_text().splitlines(),delimiter="\t"):
        assert source([entry]).count(before)==1 and before!=after, (entry,label)
    from exports import exports
    _,aliases=exports((rust/"motion/src/lib.rs").read_text(),module_paths.values(),seen)
    stage["root_aliases"]=len(aliases)
    stage["joined_files"]=len(files)
    body = source(files)
    src.write_text(body)
    stage["sha256"] = hashlib.sha256(body.encode()).hexdigest()
    verify(src,"native64")
    call(laser,"build",src,"--release","--lean","--emit-abi",abi,
         "--static-lib",abi/"libmotion.a","--json")
    call("rustc","-O","--edition=2021","--crate-name","laser_motion","--crate-type","rlib",
         abi/"motion.rs","-Lnative="+str(abi),"-lstatic=motion","--out-dir",abi)
    return body


def replay(body):
    global stage
    stage = report["rung2"]
    cases=harvest()
    tests=body+"\n".join(cases.values())+"\n"+(oracle/"boundary.lsrk").read_text()
    src = d/"replay.lsrk"
    src.write_text(tests)
    verify(src,"wasm32")
    result = json.loads(call(laser,"test",src,"--json"))
    assert result["ok"] and result["arms"]==arms and result["passed"]>0
    stage.update(arms=arms,passed=result["passed"],refused=[])
    with open(oracle/"mutations.tsv") as f:
        mutations = list(csv.reader(f,delimiter="\t"))
    # A development restart can resume unchanged, independently compiled
    # mutants. Default checks always replace the receipts with fresh runs.
    receipts=d/"refusals"
    receipts.mkdir(exist_ok=True)
    def digest(path):
        return hashlib.sha256(Path(path).read_bytes()).hexdigest()
    context=[report["compiler_pin"],report["host"],report["rustc"],
             digest(laser),digest(os.environ["LASER_LEAN_CHECK"]),
             digest(shutil.which("clang")),digest(shutil.which("llvm-ar") or shutil.which("ar"))]
    stage["mutation_context"]=context
    stage["resumed"]={}
    def try_refuse(row):
        assert pin.read_text().strip()==report["compiler_pin"], "compiler changed during mutations"
        entry, label, before, after = row
        playback=["engine_first_frame","engine_schedule","engine_clock"]
        playback_deps=["vendor/base/text"]+num+color+["velocity","word","easing","math","spring","property","transition","animation"]
        reorder=["gesture_reorder_mod","gesture_reorder_helpers","gesture_reorder_a11y"]
        deps = {
            **{e:["vendor/base/text"]+num+color+["velocity","word","easing","math","spring","property","transition","parse","engine_clock","gesture_mod","gesture_types","gesture_program","gesture_dsl","gesture_commit","gesture_arena_mod","gesture_arena_step"]+[x for x in reorder if x!=e] for e in reorder},
            **{e:["vendor/base/text"]+num+color+["velocity","word","easing","math","spring","property","transition","parse","engine_clock","gesture_mod","gesture_types","gesture_program","gesture_dsl",other] for e,other in [("gesture_arena_mod","gesture_arena_step"),("gesture_arena_step","gesture_arena_mod")]},
            "gesture_script": num+color_math+["velocity","gesture_mod","gesture_types","math"],
            "gesture_dsl": ["vendor/base/text"]+num+color+["velocity","word","easing","math","spring","property","transition","parse","gesture_types","gesture_mod","gesture_program"],
            "gesture_runtime": ["vendor/base/text"]+num+color+["velocity","word","easing","math","spring","property","gesture_types","gesture_mod","gesture_program","gesture_commit"],
            "gesture_program": num+color+["velocity","word","easing","math","spring","property","gesture_types","gesture_mod"],
            "gesture_commit": ["vendor/base/text"]+num+["velocity"],
            "gesture_mod": num+["velocity","gesture_types"],
            "gesture_types": num+["velocity","gesture_mod"],
            "engine_hold": playback_deps+["engine_slots","engine_links","engine","engine_first_frame","engine_clock"],
            "engine_played": playback_deps+["engine_slots","engine_links","engine","engine_path"],
            "engine_path": playback_deps+["engine_slots","engine_links","engine","engine_played"],
            "engine_animate": playback_deps+["engine_slots","engine_first_frame","engine_clock","engine_timeline"],
            "engine_timeline": playback_deps+["engine_slots","engine_first_frame","engine_clock","engine_animate"],
            **{e:playback_deps+[f for f in playback if f!=e] for e in playback},
            "velocity": [], "word": num, "math": color_math,
            "easing": num+["velocity","word"],
            "spring": num+color_math+entries[:4],
            "uikit": num+color_math+entries[:5],
            "property": num+color+["velocity"],
            "color_css": num+color+["velocity","property","color"],
            "color": num+color+["velocity","property","color_css"],
            "path": num+["velocity"],
            "transition": num+color+["velocity","word","easing","math","spring","property"],
            "animation": num+color+["velocity","word","easing","math","spring","property","transition","animation_schedule"],
            "engine_slots": num+color+["velocity","property"],
            "engine": num+color+["velocity","word","easing","math","spring","property","transition","animation","animation_schedule","engine_slots","engine_links","engine_index"],
            "engine_index": num+color+["velocity","word","easing","math","spring","property","transition","animation","animation_schedule","engine_slots","engine_links","engine"],
            "engine_links": num+color+["velocity","word","easing","property"],
            "animation_parse": ["vendor/base/text"]+num+color+["velocity","word","easing","math","spring","property","transition","color_css","color","parse","animation","animation_schedule"],
            "animation_schedule": num+color+["velocity","word","easing","math","spring","property","transition","animation"],
            "parse": ["vendor/base/text"]+num+color+["velocity","word","easing","math","spring","property","transition"]
        }[entry]
        original=source([entry])
        assert original.count(before)==1 and before!=after, (entry,label)
        mutant = d/("mutant_"+entry+"_"+label+".lsrk")
        replay_case=cases[{"color_css":"color","animation_schedule":"animation","engine_index":"engine","engine_first_frame":"engine_clock","engine_schedule":"engine_clock","engine_timeline":"engine_animate","engine_path":"engine_played","gesture_mod":"gesture_types","gesture_arena_step":"gesture_arena_mod","gesture_reorder_a11y":"gesture_reorder_mod","gesture_reorder_helpers":"gesture_reorder_mod"}.get(entry,entry)]
        mutant.write_text(source(deps+["types"])+original.replace(before,after)+replay_case)
        key=hashlib.sha256(json.dumps([context,digest(mutant),entry,label,
                                         "test","--json"]).encode()).hexdigest()
        receipt=receipts/(key+".json")
        if resume and receipt.exists():
            v=json.loads(receipt.read_text())
            stage["resumed"][entry+"/"+label]=key
        else:
            v=json.loads(call(laser,"test",mutant,"--json",reject=True))
        assert v["failed"]>0 and v["arms"]==arms and not v["ok"], (label, v)
        assert pin.read_text().strip()==report["compiler_pin"], "compiler changed during mutation"
        receipt.write_text(json.dumps(v))
        return entry+"/"+label

    def refuse(row):
        try:
            return try_refuse(row)
        except Exception as error:
            print("Mutation failed",row[:2],error,flush=True)
            raise

    # Each test may spawn a compiler. Keep at most two tests in flight
    # and run Cargo separately.
    start=len(stage["commands"])
    with ThreadPoolExecutor(max_workers=2) as pool:
        for refused in pool.map(refuse,mutations):
            stage["refused"].append(refused)
    stage["commands"][start:]=sorted(stage["commands"][start:])
    print(stage["vectors"],len(stage["refused"]),"mutations refused",flush=True)
    stage = report["wasm32"]
    verify(d/"motion.lsrk","wasm32")
    for module in ("motion","replay"):
        meta = json.loads(call(laser,"build",d/(module+".lsrk"),"--release","--lean",
                               "--target=wasm32","--wasm-ld-arg","-zstack-size=1048576",
                               "-o",d/(module+".wasm"),"--json"))
        stage[module+"_bytes"]=meta["wasm_bytes"]
    stage["tests"]=json.loads(call("node",oracle/"wasm.mjs",d/"replay.wasm"))
    stage["wide_products"]=1024
    assert len(stage["tests"])==result["passed"]


def timings(env):
    programs = {}
    for folder in ("stock","integrated"):
        examples = d/folder/"motion/examples"
        examples.mkdir(exist_ok=True)
        shutil.copy(oracle/"bench.rs",examples)
        cargo(folder,"build","--release","-p","exact-motion","--example","bench",
              env=env if folder=="integrated" else None)
        programs[folder] = target/folder/"release/examples/bench"
    samples = []
    check = None
    for n in range(9):
        order = ["stock","integrated","control"]
        order = order[n%3:] + order[:n%3]
        if n%2: order.reverse()
        sample = {}
        for key in order:
            binary = programs.get(key, programs["stock"])
            # Darwin time reports bytes of peak resident memory for the whole process.
            bsd = sys.platform=="darwin"
            raw = call("/usr/bin/time","-l" if bsd else "-v",binary)
            ns,digest,bits,size = map(int,raw.splitlines()[0].split())
            if check is None: check = (digest,bits)
            assert check == (digest,bits)
            rss = int(re.search(r"(\d+)\s+maximum resident set size",raw)[1]) if bsd else 1024*int(re.search(r"Maximum resident set size \(kbytes\): (\d+)",raw)[1])
            sample[key]=dict(ns=ns,rss_bytes=rss,tracker_bytes=size)
        samples.append(sample)
        print(json.dumps(sample),flush=True)
    stage.update(workload="drag_60hz",operations=100000,checksum=check,samples=samples)


def main():
    global stage
    assert pin.read_text().strip()==report["compiler_pin"], "refresh the environment for the current compiler"
    abi.mkdir(exist_ok=True,parents=True)
    tools = d/"bin"
    tools.mkdir(exist_ok=True)
    if shutil.which("llvm-ar") and not (tools/"ar").exists(): (tools/"ar").symlink_to(shutil.which("llvm-ar"))
    os.environ["PATH"]=str(tools)+":"+os.environ["PATH"]
    report["rustc"]=call("rustc","--version").strip()
    workspace("stock")
    if not bench: stage["stock"]=suites("stock")
    stage=report["rung1"]
    body=build()
    if not bench: replay(body)
    integrate()


def link_adapter(original,impl):
    decl=original[original.index("use super::*;"):original.index("impl EngineLinks {")]
    decl=decl.replace("pub struct EngineLinks {","pub struct EngineLinks {\n    mode:u32,")
    names=re.findall(r"pub\(super\) (\w+):",decl)
    argc=[3,2,1,3,3,3,3,3,3,4,3,3,1,1,3,3,4,1,3,3,4,4,5,4,3,4,4]
    assert len(names)==len(argc)==27
    call("rustc","--edition=2021",oracle/"link_table.rs","--extern","laser_motion="+str(abi/"liblaser_motion.rlib"),
         "-Lnative="+str(abi),"-o",d/"link_table")
    rows=call(d/"link_table").splitlines()
    assert len(rows)==2
    tables=[]
    for mode,row in enumerate(rows):
        label,*tags=row.split()
        assert len(tags)==27
        which=["ALL","SETTLE"][mode]
        fields=[f'name:"{label}"',f'mode:{mode}']
        for name,arity,tag in zip(names,argc,map(int,tags)):
            if tag==0: value="Engine::"+name+"_full"
            elif tag==1: value="settle_observe"
            elif tag==2: value="settle_advance"
            else:
                body={3:"None",4:"()",5:"Ok(())",6:"Ok(engine.now)",7:"Ok(None)",8:"Ok(false)",9:"false"}[tag]
                args=["_"]*arity
                if tag==6: args[0]="engine"
                value="|"+",".join(args)+"|"+body
            fields.append(name+":"+value)
        tables.append(f"/// Static {which} table.\npub const {which}:EngineLinks=EngineLinks{{"+",".join(fields)+"};\n")
    return impl.replace("// DECLARATIONS",decl).replace("// TABLES","\n".join(tables))


def engine_adapter(original,impl):
    head=original[original.index("use crate::property"):original.index("use std::collections")]
    head+=original[original.index("mod animate;"):original.index("/// Bitwise")]
    head+=original[original.index("/// One process-unique"):original.index("// Engine keys")]
    head+=original[original.index("/// The motion state of every node"):original.index("impl Engine {")]
    head=head.replace("HashSet<(u64, Property), BuildHasherDefault<SlotHasher>>","Set<(u64, Property)>").replace("BTreeSet<","Set<").replace("BTreeMap<","Table<")
    if "engine_animate" in entries: head=head.replace("lowered: [bool; Property::SLOTS]","lowered: u32")
    assert "fn " not in head
    return impl.replace("// DECLARATIONS",head).replace("// INDEX",(adapt/"engine_index.rs").read_text()).replace("// ROWS",(oracle/"engine_rows.rs").read_text())


def cross_checks(base):
    # Give the integrated library a distinct crate ID to compare both
    # implementations in one process, using the stock cargo artifacts.
    linked=d/"libported.rlib"
    call("rustc","--edition=2021","-O","--crate-type","rlib","--crate-name","ported",
         "--extern","laser_motion="+str(abi/"liblaser_motion.rlib"),base/"motion/src/lib.rs","-o",linked)
    call("rustc","--edition=2021","-O","--extern","ported="+str(linked),"-Ldependency="+str(abi),
         *dependencies(stock_libraries()),oracle/"grammar.rs","-o",d/"grammar")
    seed,inputs,checks=map(int,call(d/"grammar","1000000").split())
    assert inputs>=1000000 and checks==inputs*21
    stage["generated"]=dict(seed=seed,inputs_per_entry=inputs,comparisons=checks)
    from negative import omissions
    stage["adapter_omission"]=omissions(abi,d,target,["engine_index"]+entries,call)
    assert stage["adapter_omission"]["controls_passed"]==stage["passed"]["exact-motion"]
    print("Generated",checks,"comparisons and rejected omissions in",
          len(stage["adapter_omission"]["refused_by_module"]),"modules",flush=True)


def integrate():
    global stage
    stage=report["rung3"]
    base=workspace("integrated")
    for entry in entries:
        dest=base/"motion/src"/module_paths[entry]
        original=dest.read_text()
        impl=(adapt/(entry+".rs")).read_text()
        if entry=="engine_links": impl=link_adapter(original,impl)
        if entry=="engine": impl=engine_adapter(original,impl)
        if entry.startswith("gesture_"):
            from gesture import adapter
            impl=adapter(entry,original,impl)
        if entry=="engine_hold":
            decl=original[original.index("use super::"):original.index("impl HoldToken {")]
            decl+=original[original.index("/// A hold's identity"):original.index("impl TransformHold {")]
            decl+=original[original.index("/// How ownership"):original.index("impl Engine {")]
            impl=impl.replace("// DECLARATIONS",decl)
        if entry=="engine_path":
            impl=impl.replace("// DECLARATIONS",original[original.index("/// One path"):original.index("impl PathTrack {")])
        if entry=="engine_played":
            impl=impl.replace("// DECLARATIONS",original[original.index("use super::*;"):original.index("impl Engine {")])
        if entry=="engine_timeline":
            impl=impl.replace("// DECLARATIONS",original[original.index("/// What a consumer"):original.index("/// The timelines, in declaration order")])
        if entry=="engine_animate":
            impl=impl.replace("// DECLARATIONS",original[original.index("/// One animation playing"):original.index("impl AnimationPlay {")])
        if entry=="animation":
            decl=original[original.index("mod parse;"):original.index("impl Direction")]
            for name,following in [("pub struct Keyframe {","impl Keyframe {"),
                                   ("pub struct Keyframes(","impl std::fmt::Display"),
                                   ("pub enum Phase","impl Keyframes {")]:
                start=original.rindex("\n\n",0,original.index(name))
                decl+=original[start:original.index(following)]
            names=re.search(r'MOTION_ANIMATION_NAMES: Slice\[u8\]=b"([^"]*)"',source(["animation"]))[1]
            decl+='\nconst NAMES:&str="'+names+'";\n'
            assert "fn " not in decl
            impl=impl.replace("// DECLARATIONS",decl).replace("// ROWS",(oracle/"anim_rows.rs").read_text())
        if entry=="animation_parse":
            decl=declarations(original,["Role","Slots"])
            decl+=original[original.index("/// The eight longhands"):original.index("impl Animation {")]
            decl+=original[original.index("/// The most axes"):]
            assert "fn " not in decl
            impl=impl.replace("// DECLARATIONS",decl)
        if entry=="parse":
            decl=declarations(original,["ParseError"])
            decl+=original[original.index("///",original.index("pub(crate) fn time")):original.index("pub(crate) fn easing")]
            assert "fn " not in decl
            impl=impl.replace("// DECLARATIONS",decl)
        if entry=="transition":
            decl=declarations(original,["TransitionProperty","TimingFunction","Transition","TransitionError"],["MAX_TRANSITIONS"])
            for name,following in [("pub struct Transitions","impl Transitions"),("pub(crate) struct Running","impl Running")]:
                start=original.rindex("\n\n",0,original.index(name))
                decl+=original[start:original.index(following)]
            names="".join(re.search(r"MOTION_"+name+r'_NAMES: Slice\[u8\]=b"([^"]*)"',source([name.lower()]))[1]
                          for name in ["PROPERTY","TRANSITION"])
            decl+='\nconst NAMES:&str="'+names+'";\n'
            assert "fn " not in decl
            impl=impl.replace("// DECLARATIONS",decl)
        if entry=="color_css":
            impl=impl.replace("// DECLARATIONS",declarations(original,["Rgba","Parsed"]))
        if entry=="property":
            decl=declarations(original,["Property","Value"])
            names=re.search(r'MOTION_PROPERTY_NAMES: Slice\[u8\]=b("[^"]*")',source(["property"]))[1]
            decl+='\nconst NAMES: &str = '+names+';\n'
            consts=original[original.index("    /// Every authorable"):original.index("    /// The CSS property name")]
            impl=impl.replace("// DECLARATIONS",decl).replace("// CONSTANTS",consts)
        if entry=="path":
            decl=declarations(original,["PathCommand"])
            decl+=original[original.index("/// A path's data"):original.index("impl PathValue")]
            impl=impl.replace("// DECLARATIONS",decl)
        if entry=="uikit":
            decl = declarations(original,["Branch","Resolved","UikitError"],
                                ["EPSILON","MIN_DURATION","MAX_END","MIN_RATIO"])
            impl=impl.replace("// DECLARATIONS",decl)
        if entry=="spring":
            decl = declarations(original,["SpringConfig","SpringError","SpringSample","Keyframe"],
                                ["REST_THRESHOLD","MAX_DURATION","SAMPLE_RATE"])
            impl=impl.replace("// DECLARATIONS",decl)
        if entry=="easing":
            decl = original[original.index("/// Where"):original.index("impl StepPosition")]
            decl += original[original.index("///",original.index("\n}",original.index("impl StepPosition"))):original.index("impl std::fmt::Display")]
            impl=impl.replace("// DECLARATIONS",decl)
        if entry!="engine_slots" and "#[cfg(test)]" in original:
            impl+="\n"+original[original.index("#[cfg(test)]"):]
        dest.write_text(impl)
    from exports import exports
    root=base/"motion/src/lib.rs"
    public,aliases=exports(root.read_text(),module_paths.values(),re.findall(r"^(?:pub )?(?:fn|sum|record|const) (\w+)",(d/"motion.lsrk").read_text(),re.M))
    root.write_text((adapt/"lib.rs").read_text().replace("// EXPORTS",public))
    flags=f"-Ldependency={abi} --extern=laser_motion={abi}/liblaser_motion.rlib"
    env={"RUSTFLAGS":flags,"RUSTDOCFLAGS":flags}
    if bench:
        stage = report["bench"]={}
        timings(env)
    else:
        stage["bypassed"]=["motion/src/"+module_paths[e] for e in entries]+["motion/src/lib.rs"]
        stage["passed"]=suites("integrated",env)
        assert stage["passed"]==report["setup"]["stock"]
        cross_checks(base)
        with open("coverage.csv") as f:
            sources={row["rust_path"] for row in csv.DictReader(f) if row["kind"]=="src"}
        assert set(stage["bypassed"])==sources
    assert pin.read_text().strip()==report["compiler_pin"], "compiler changed, repeat the run"
    if not bench: report["crate_rung3"]=True


try:
    main()
except Exception as e:
    report["failures"].append(str(e))
    raise
finally:
    Path("baseline.json" if bench else "evidence.json").write_text(json.dumps(report,indent=2)+"\n")
