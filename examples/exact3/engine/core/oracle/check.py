"""Reproduce the lead rows in one scratch directory. Keep failures visible."""
import fcntl, shutil, csv, hashlib, json, os, platform, re, shlex, subprocess, sys, tempfile
from pathlib import Path
from collections import Counter

from join import diagnosis, groups, ledgers, join, production
src=Path(__file__).resolve().parent.parent
out=Path(tempfile.mkdtemp(prefix="core.",dir=os.environ["TMPDIR"]))
print(out,flush=True)
os.chdir(out)
pin_file=Path(os.environ.get("KPORT","."))/"compiler-pin"
def pin():
    if pin_file.is_file(): return pin_file.read_text().strip()
    return os.environ.get("LASER_PIN") or "sha256:"+sha(laser)
laser=os.environ["LASER"]
rust=Path(os.environ["RUST_TREE"])
cargo=["cargo","test","--offline","--locked","--no-fail-fast"]
def tool(*args):
    return subprocess.check_output(args,cwd=rust,text=True).strip()
compiler=tool("rustup","which","rustc")
def sha(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()

def cpu_model():
    info=Path("/proc/cpuinfo")
    if info.is_file():
        for line in info.read_text().splitlines():
            if line.startswith("model name"): return line.split(":",1)[-1].strip()
    if platform.system()=="Darwin":
        model=subprocess.run(["sysctl","-n","machdep.cpu.brand_string"],capture_output=True,text=True)
        if model.returncode==0: return model.stdout.strip()
    return platform.processor() or platform.machine()

evidence={
    "crate":"exact-core",
    "scope":"common declarations, lead A, landed group checks and native production join",
    "manifest_sha256":sha(src/"GROUPS.tsv"),
    "exact3_pin":os.environ.get("EXACT3_PIN","fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f"),
    "compiler_pin":pin(),
    "host":dict(system=platform.platform(),machine=platform.machine(),
                cpu=cpu_model(),
                rust=tool(compiler,"--version"),clang=tool("clang","--version").splitlines()[0],
                node=tool("node","--version")),
    "rungs":{str(i):[] for i in [1,2,3]},
    "baseline":[],
    "failures":[],
}
def clean(s):
    return s.replace(str(src),"$CORE").replace(str(out),"$OUT").replace(str(rust),"$RUST_TREE").replace(laser,"$LASER").replace(compiler,"$RUSTC")

def record(final=False):
    # An interrupted gate must not replace the preceding complete report.
    target=out/"evidence.json"
    if final:
        target=Path(sys.argv[1]) if len(sys.argv)>1 else src/"evidence.json"
    with tempfile.NamedTemporaryFile(mode="w",dir=target.parent,delete=False) as f:
        json.dump(evidence,f,indent=2)
        f.write("\n")
    Path(f.name).replace(target)

def run(rung, name, args, cwd=out, allow=False, **env):
    section=evidence["rungs"][str(rung)] if rung else evidence["baseline"]
    command=clean(shlex.join([str(v) for v in args]))
    print(command,flush=True)
    entry={"name":name,"cwd":clean(str(cwd)),"command":command}
    section.append(entry)
    log=out/(name+".log")
    with log.open("w") as f:
        proc=subprocess.run(args,stdout=f,stderr=subprocess.STDOUT,cwd=cwd,env={**os.environ,**env})
    text=log.read_text()
    entry["exit"]=proc.returncode
    if proc.returncode:
        evidence["failures"].append(name)
        if not allow:
            msg=diagnosis(args[2],text) if len(args)>2 and args[1]=="verify" else text[-2400:]
            entry["diagnostic"]=clean(msg)
            print(msg)
            raise RuntimeError(name)
    return entry,text

def suite(log):
    cases=re.findall(r"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;",log)
    assert cases
    result=dict(zip(("passed","failed","ignored"),map(sum,zip(*(map(int,x) for x in cases)))))
    if result["failed"]:
        result["output"]=re.findall(r"---- [^\n]+ stdout ----.*?(?=\n\nfailures:|\n---- )",log,re.S)
        for msg in result["output"]: print(msg)
    print(result["passed"],"passed,",result["failed"],"failed",flush=True)
    return result

def baseline():
    for profile in ["debug","release"]:
        args=cargo+["-p","exact-core"]+([] if profile=="debug" else ["--release"])
        entry,log=run(0,"rust-"+profile,args,rust,allow=True)
        entry.update(suite(log))

    params={"EXACT_CORE_PLAN_CENSUS_OUTPUT":str(out/"stock.tsv"),
            "CARGO_PROFILE_DEV_DEBUG":"0","CARGO_TARGET_DIR":str(Path(os.environ["TMPDIR"])/"adapter-target")}
    entry,log=run(0,"stock-census",cargo+["-p","exact-core-plan","--test","census"],rust,allow=True,**params)
    entry.update(suite(log))
    entry["candidate"]=sha("stock.tsv")
    entry["first_lines"]=Path("stock.tsv").read_text().splitlines()[:3]
    entry["stored_first_lines"]=(rust/"engine/core-plan/tests/census.tsv").read_text().splitlines()[:3]
    entry["identical_through_adapter"]=entry["candidate"]==sha("integrated/adapter.tsv")
    assert entry["identical_through_adapter"]
    for package,tests in [
        ("exact-core-http",["--test","cost_controls"]),
        ("exact-core-layout",["--test","turns","--","--exact",
            "census::every_public_call_has_a_place","a_long_ascii_run_keeps_one_grapheme_table"])
    ]:
        entry,log=run(0,"stock-"+package,cargo+["-p",package,*tests],rust,allow=True,**params)
        entry.update(suite(log))

def harvest():
    entry,log=run(2,"oracle",["bash",src/"oracle/harvest.sh"])
    entry["builds"]=["cargo build --offline --locked -p exact-core"+mode for mode in [""," --release"]]
    entry["results"]=[s for s in log.splitlines() if s.startswith("Rust ")]
    print(*entry["results"],sep="\n")
    entry["vectors"]={p.name:sha(p) for p in sorted([*out.glob("*.bin"),Path("bounds.txt")])}
    _,contents=run(2,"embed",["python3",src/"oracle/vectors.py"])
    Path("vectors.lsrk").write_text(contents)

def verify_counts(text):
    v=json.loads(text)
    assert v["ok"] and v["lean_certify_ok"]
    approved,total=v["lean_approved_sites"],v["lean_total_sites"]
    print(approved,"approved,",total-approved,"residual")
    return {"lean_approved":approved,"lean_residual":total-approved,"lean_total":total}

def schema():
    d=out/"schema"
    d.mkdir()
    entry,_=run(1,"imports",["python3",src/"oracle/imports.py"],d)
    entry.update(json.loads((d/"imports.json").read_text()))

def landed():
    # A group's driver can regenerate evidence without writing another
    # writer's tracked files. All sibling K sources remain available.
    folder=out/"groups"
    shutil.copytree(src,folder)
    evidence["groups"]={}
    for name in groups():
        here=folder/name
        info=evidence["groups"][name]={}
        if not (here/"check.sh").is_file():
            info["check"]="pending"
            continue
        # Only count evidence written during this invocation.
        (here/"evidence.json").unlink(missing_ok=True)
        entry,log=run(1,"group-"+name,["bash","check.sh"],here,allow=True,CORE=str(folder))
        info["check"]=entry["exit"]
        if (here/"evidence.json").is_file():
            info["evidence_sha256"]=sha(here/"evidence.json")
            if not entry["exit"]:
                detail=json.loads((here/"evidence.json").read_text())
                info["tests"]=detail["tests"]
                info["lean"]=detail["lean"]
                for field in ("paged","wasm_tests","native_only"):
                    if field in detail:
                        info[field]=detail[field]
                if "integration" in detail:
                    info["integration"]={pkg:{k:result[k] for k in ("passed","failed","ignored","calls")}
                                         for pkg,result in detail["integration"].items()}
                info["mutations_rejected"]=len(detail["mutations"])
                inputs=detail.get("inputs",detail.get("vectors",{}))
                info["abi_vector_bytes"]=sum(v["bytes"] for v in inputs.values())
                print(name,info,flush=True)
        elif not entry["exit"]:
            evidence["failures"].append("missing evidence for "+name)
        if entry["exit"]:
            info["diagnostic"]=clean(log[-1800:])
            print(info["diagnostic"])

def shared():
    # The published K (shared/, EXPORTS.md): every module alone, on the
    # three native arms, wasm32 and Lean for both targets.
    entry,_=run(1,"shared",["bash",src/"shared/check.sh"])
    detail=json.loads((src/"shared/evidence.json").read_text())
    entry["modules"]=detail["modules"]
    for name,module in detail["modules"].items():
        print(name,module["native"],module["lean"],module["wasm_tests"],flush=True)

def combined():
    files=production()
    unit=Path("joined.lsrk")
    unit.write_text(join(files))
    item,log=run(1,"verify-joined",[laser,"verify",unit,"--target=native64","--lean","--json"])
    item.update(verify_counts(log))
    item.update(join=files,sha256=sha(unit))
    run(1,"build-joined",[laser,"build",unit,"--target=native64","--release","--lean","--emit-abi","joined"])
    # The same joined crate for wasm32, as `./check.sh build` makes it.
    item,log=run(1,"verify-joined-wasm32",[laser,"verify",unit,"--target=wasm32","--lean","--json"])
    item.update(verify_counts(log))
    run(1,"build-joined-wasm32",[laser,"build",unit,"--target=wasm32","--release","--lean","-o","joined.wasm"])

def builds():
    native=production()+["oracle/base_tests",
            "oracle/window_trace","oracle/native","lead/types_tests","lead/slot_tests"]
    native.insert(native.index("lead/window_storage")+1, "lead/window2d_tests")
    portable=["types","lead/table_work","lead/action_bits","lead/window2d","oracle/window_trace","oracle/wasm"]
    for target,unit,files in [("native64","engine",native),("wasm32","portable",portable)]:
        source=join(files)
        if unit=="portable":
            source=source.replace("Arena[u64]","Slice[u64]")
        path=Path(unit+".lsrk")
        path.write_text(source)
        item,log=run(1,"verify-"+target,[laser,"verify",path,"--target="+target,"--lean","--json"])
        item.update(verify_counts(log))
        item.update(join=files,sha256=sha(path))
        args=["--emit-abi","native"] if unit=="engine" else ["-o","core.wasm"]
        run(1,"build-"+target,[laser,"build",path,"--release","--lean","--target="+target,*args])

def contracts():
    entry,log=run(2,"contracts",["python3",src/"oracle/contract.py"])
    entry.update(json.loads(log))

def parity():
    replay=["oracle/window_replay","oracle/table_replay","oracle/action_replay","oracle/column_replay","oracle/slot_replay"]
    engine=Path("engine.lsrk").read_text()
    Path("replay.lsrk").write_text(engine+Path("vectors.lsrk").read_text()+join(replay,engine))
    test,log=run(2,"replay",[laser,"test","replay.lsrk","--target=native64","--json"])
    data=json.loads(log)
    assert data["ok"] and data["arms"]==["native-o3","native-asan-ubsan","pilot"]
    test.update({k:data[k] for k in ["arms","passed","failed"]})
    test["sha256"]=sha("replay.lsrk")
    print(test["passed"],"tests per arm")
    run(2,"clang",["clang","-std=c11","-O3","-ffp-contract=off","-c","native/engine.c","-o","engine.o"])
    run(2,"bindings",[compiler,"--edition","2021","-C","opt-level=3","-C","panic=abort",
                     "-C","link-arg=engine.o",src/"oracle/native.rs","-o","diff"],
                     CORE_BINDINGS=str(out/"native/engine.rs"))
    for name,args in [("native",["./diff"]),("wasm",["node",src/"oracle/wasm.mjs"])]:
        entry,log=run(2,name,args)
        entry["results"]=log.splitlines()
        print(log.strip())
    entry,log=run(2,"mutations",["python3",src/"oracle/mutations.py"])
    entry["command_each"]="$LASER test <group>_seed.lsrk --target=native64"
    entry["seeds"]=json.loads(Path("mutations.json").read_text())
    entry["rejected"]=len(entry["seeds"])
    print(entry["rejected"],"mutations rejected")

def integration():
    folder=out/"integrated"
    folder.mkdir()
    entry,_=run(3,"adapter",["bash",src/"oracle/adapter/run.sh"],folder)
    entry["clone_probe"]={"snapshots":4,"steps":16,"cell_lookups":256,"exhaustion_snapshots":2,"exhaustion_steps":3}
    entry["required_suites"]=["exact-core","exact-sdui-host"]
    entry["supplementary_suites"]=["exact-core-eval","exact-core-data","exact-core-http","exact-core-layout","exact-core-plan"]
    entry["instrumentation"]="clang -O3 -ffp-contract=off -fprofile-instr-generate, clang -r -nostdlib -fprofile-instr-generate, llvm-profdata merge and show --all-functions --counts"
    entry["bypassed"]=["src/window2d.rs","src/table_work.rs","src/vm/action.rs"]
    entry["bypassed_items"]={"src/codec.rs":["BinaryCodec","RecordView","FieldValue width and write","wire validation and field reads","KeyedIndex"]}
    entry["mode"]="debug assertions, profiled optimized K, unmodified Rust tests"
    entry.update(verify_counts((folder/"bridge.json").read_text()))
    entry["build"]="$LASER build bridge.lsrk --release --lean --owner CoreWindow2D --emit-abi bridge"
    loan=json.loads((folder/"index_tests.json").read_text())
    assert loan["ok"] and loan["passed"]==1 and loan["arms"]==["native-o3","native-asan-ubsan","pilot"]
    entry["index"]={
        "build":"$LASER build index.lsrk --release --lean --owner CoreIndexBridge --emit-abi index",
        "verify":"$LASER verify index.lsrk --target=native64 --lean --json",
        "test":"$LASER test index_tests.lsrk --target=native64 --json",
        "probe":"LLVM_PROFILE_FILE=$BRIDGE/index_probe.profraw ./index_probe",
        "probe_result":(folder/"index_probe.log").read_text().strip(),
        "tests":{k:loan[k] for k in ["arms","passed","failed"]},
        **verify_counts((folder/"index.json").read_text()),
    }
    for package in entry["required_suites"]+entry["supplementary_suites"]:
        counts=(folder/(package+".counts")).read_text()
        hits={k:int(n) for k,n in re.findall(r"^  ([^ \n]+):\n    Hash: .*\n    Counters: .*\n    Function count: (\d+)",counts,re.M)
              if "CoreIndexBridge_call_" in k or k.startswith("laser_core_wire_") or k in ["laser_core_held_bits","laser_core_table_read","laser_core_table_publish","laser_core_action_export"] or "CoreWindow2D_call_scroll_step" in k}
        status=int((folder/(package+".exit")).read_text())
        if status:
            evidence["failures"].append("adapter-"+package)
        entry[package]={"exit":status,"command":shlex.join(cargo+["-p",package]),**suite((folder/(package+".log")).read_text()),"generated_C_calls":hits}
        print(package,hits)
    for pkg in entry["required_suites"]:
        assert not entry[pkg]["exit"] and entry[pkg]["passed"]>0 and not entry[pkg]["failed"],pkg
    assert entry["exact-sdui-host"]["generated_C_calls"]["laser_core_table_publish"]>0
    assert entry["exact-core-plan"]["generated_C_calls"]["laser_core_action_export"]>0
    assert entry["exact-core-plan"]["generated_C_calls"]["laser_core_held_bits"]>0
    assert entry["exact-core"]["generated_C_calls"]["laser_core_table_publish"]>0
    index_hits={k.split("CoreIndexBridge_call_",1)[1]:n
                for k,n in entry["exact-core"]["generated_C_calls"].items()
                if "CoreIndexBridge_call_" in k}
    for op in ["open","lookup","insert","edit_key","publish","snapshot","release","force","first","hash_key"]:
        assert index_hits.get(op,0)>0,op
    assert index_hits["open"]+index_hits["snapshot"]==index_hits["release"]
    for op in ["encode","decode","validate","field","count"]:
        assert entry["exact-core"]["generated_C_calls"]["laser_core_wire_"+op]>0,op
    assert any("CoreWindow2D_call_scroll_step" in k and n for k,n in entry["exact-core"]["generated_C_calls"].items())

def inventory():
    from base_snapshot import check_base
    base=evidence["base_snapshot"]=check_base(src)
    # A copy older than the newest snapshot joins, but the full check fails (R13).
    assert not base["stale"],"stale vendored base: "+", ".join(base["stale"])
    rows=[]
    hashes={}
    for ledger in ledgers():
        hashes[str(ledger.relative_to(src))]=sha(ledger)
        with ledger.open() as f:
            part=list(csv.DictReader(f))
        for row in part:
            for path in row["k_paths"].split():
                unit=(ledger.parent/path).resolve()
                assert unit.is_file() and src in unit.parents,unit
        rows.extend(part)
    files={p.relative_to(rust).as_posix():len(p.read_bytes().split(b"\n")) for p in (rust/"engine/core").rglob("*.rs")}
    assert len(files)==len(rows)==94 and sum(files.values())==39628
    assert files=={r["rust_path"]:int(r["rust_lines"]) for r in rows}
    assert all(r["kind"] in {"build","src","test","example"} and 0<=int(r["rung"])<=3 for r in rows)
    evidence["coverage"]={"ledgers":hashes,"rows":len(rows),
        "status":dict(Counter(r["status"] for r in rows)),"rung":dict(Counter(r["rung"] for r in rows))}
    print(evidence["coverage"])
    assert evidence["compiler_pin"]==pin(),"compiler changed during this run"

def phases(*checks):
    for phase in checks:
        try:
            phase()
        except Exception as e:
            print(phase.__name__,repr(e),flush=True)
            evidence["failures"].append(phase.__name__+": "+clean(str(e)))
        record()

phases(shared,combined,harvest,schema,landed,builds,contracts,parity)
# A later merge may finish K replay while this run is still using the
# same Cargo target. Keep adapter builds and their stock controls together.
with (out.parent/"adapter.lock").open("a") as lock:
    fcntl.flock(lock,fcntl.LOCK_EX)
    phases(integration,baseline,inventory)
    record(final=True)
print("Failures",evidence["failures"],flush=True)
sys.exit(int(bool(evidence["failures"])))
