"""Reproduce the scene evidence. A failed stage cannot earn its rung."""
from collections import Counter
import csv
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys
import join
from counts import counts

src = Path(__file__).resolve().parents[1]
env = os.environ
from audit import audit
laser = env["LASER"]
if sys.argv[1:] not in ([],["bench"],["build"]):
    sys.exit("usage: ./check.sh [bench|build]")
bench = sys.argv[1:]==["bench"]
build = sys.argv[1:]==["build"]
results = {
    "compiler_pin": env.get("K_PIN") or env["LASER_PIN"],
    "exact3_pin": env["EXACT3_PIN"],
    "host": platform.platform(),
    "compiler_sha256": hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
    "rungs": {str(n): [] for n in range(1,4)},
}
snapshots = sorted(p for p in (src.parent/"base/snapshot").iterdir() if p.name.isdigit())
vendor = src/"vendor/base"
results["base"] = {}
for path in sorted(vendor.glob("*.lsrk")):
    matches = [p.name for p in snapshots if (p/path.name).is_file()
               and (p/path.name).read_bytes() == path.read_bytes()]
    print(path.name, "matches base snapshots", matches, flush=True)
    if not matches or matches[-1] != snapshots[-1].name:
        sys.exit(f"refresh {path.name} from base {snapshots[-1].name}")
    results["base"][path.name] = matches[-1]

dest = src/"evidence.json"
def save():
    if not bench and not build:
        dest.write_text(json.dumps(results,indent=2)+"\n")

clean=lambda s:s.replace(str(src),"$src").replace(laser,"$LASER").replace(env["TMPDIR"],"$TMPDIR").replace(env.get("RUST_TREE") or str(src),"$RUST_TREE").replace(env["CARGO_TARGET_DIR"],"$CARGO_TARGET_DIR")

def run(n, label, cmd, allow_failure=False):
    print("Running",label,flush=True)
    arg=[str(x) for x in cmd]
    log=Path("scene-"+label+".log")
    with log.open("w") as f:
        status=subprocess.run(arg,stdout=f,stderr=subprocess.STDOUT).returncode
    output=log.read_text(errors="replace")
    item={"stage":label,"argv":[clean(x) for x in arg],"exit":status,"log":log.name}
    results["rungs"][str(n)].append(item)
    if status:
        print(output[-1500:])
        item["failure"]=clean(output[-1500:])
    save()
    if status and not allow_failure:
        sys.exit(status)
    return item,output

def harvest():
    results["rustc"]=subprocess.check_output(["rustc","--version"],cwd=env["RUST_TREE"],text=True).strip()
    run(2,"fixtures",["python3",src/"oracle/fixtures.py"])
    run(2,"visit-counts",["python3",src/"oracle/visits.py"])
    for kind in ("vectors","native","measure"):
        run(2,"record-"+kind,["bash",src/"oracle/rust.sh",kind])
    results["vectors"]={}
    for name in join.vectors:
        data=Path(name+".bin").read_bytes()
        assert data==(src/"oracle/vectors"/(name+".bin")).read_bytes(),name
        results["vectors"][name]={**counts(name,data),"bytes":len(data),"sha256":hashlib.sha256(data).hexdigest()}
    join.assemble()
    save()

def native():
    item,out=run(1,"build", [laser,"build","scene.lsrk","--release","--lean","--target=native64",
                            "--emit-abi","abi","--static-lib",Path.cwd()/"libscene.a"])
    item["builds"]=1

def rust_suite(label,script):
    item,out=run(3,label,["bash",src/"oracle/adapter"/script],True)
    cases=re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored",out)
    item["counts"]={k:sum(int(r[i]) for r in cases) for i,k in enumerate(("passed","failed","ignored"))}
    item["failures"]=re.findall(r"^test (.*?) \.\.\. FAILED$",out,re.M)
    tests=sorted(re.findall(r"^test (.*?) \.\.\. (ok|ignored|FAILED)\b",out,re.M))
    assert tests and len(tests)==sum(item["counts"].values()),label
    assert len(item["failures"])==item["counts"]["failed"],label
    assert item["exit"]==(101 if item["failures"] else 0),label
    assert not re.search(r"^error: (could not compile|failed to run custom build|linking with)",out,re.M),label
    item["test_outcomes_sha256"]=hashlib.sha256(json.dumps(tests).encode()).hexdigest()
    item["suites"]=len(cases)
    return item,out,tests

def integration():
    stock,_,expected=rust_suite("stock","stock.sh")
    item,out,actual=rust_suite("integration","run.sh")
    item["diagnostics"]=[clean(x[:500]) for x in re.findall(r"panicked at [^\n]+\n(?:[^\n]+\n){1,4}",out)]
    item["native_cargo"]="RUSTFLAGS='--cfg exact_native --cfg exact_typography' cargo test --locked --offline -p exact-scene --lib presented_stack::"
    item["native_tabs"]="RUSTFLAGS='--cfg exact_native --cfg exact_typography' cargo test --locked --offline -p exact-scene --test unbound_tabs"
    item["packages"]=["exact-scene","exact-scene-images","exact-painted"]
    item["cargo"]="cargo test --locked --offline --no-fail-fast -p exact-scene -p exact-scene-images -p exact-painted --lib --tests"
    item["calls"]=sorted(set(Path("scene-integration.calls").read_text().splitlines())) if Path("scene-integration.calls").exists() else []
    checks=re.findall(r"^rejected overlay edits (\d+)$",out,re.M)
    item["overlay_edits_rejected"]=int(checks[-1]) if checks else 0
    controls=re.findall(r"^rejected stock and discard (\S+) (\w+) (\w+)$",out,re.M)
    item["fallback_entries"]=[" ".join(c) for c in controls]
    item["discard_edits_rejected"]=len(controls)
    assert len(controls)==len(set(controls))==item["overlay_edits_rejected"]
    item["calls_verified"]="integration call audit passed" in out
    item["stock_parity"]=(actual==expected and item["suites"]==stock["suites"]
                          and sorted(item["failures"])==sorted(stock["failures"]))
    save()
    assert item["calls_verified"] and item["overlay_edits_rejected"] and item["calls"]
    assert item["stock_parity"],(Counter(actual)-Counter(expected),Counter(expected)-Counter(actual))
    print("Stock and integration outcomes agree",item["counts"])
    return 0

wasm_args=["--release","--lean","--target=wasm32","--wasm-ld-arg","-z","--wasm-ld-arg","stack-size=1048576"]
join.assemble(replay=False)
results["audited_declarations"]=audit(Path("scene.lsrk").read_text())
save()
if build:
    native()
    run(1,"wasm-build",[laser,"build","scene.lsrk",*wasm_args,"-o","scene.wasm"])
    sys.exit(0)
if bench:
    native()
    _,output=run(2,"bench",["bash",src/"oracle/rust.sh","bench"])
    print(output)
    sys.exit(0)

harvest()
results["replay_declarations"]=audit(Path("replay.lsrk").read_text())
item,out=run(2,"replay",[laser,"test","replay.lsrk","--target=native64","--json"])
report=json.loads(out)
assert report["ok"] and not report["failed"] and not report["entry_errors"]
entry,=report["entries"]
assert (entry["path"],entry["status"])==("replay.lsrk","complete")
assert all(t["status"]=="passed" for t in entry["tests"])
names={t["name"] for t in entry["tests"]}
assert all("test_scene_vector_"+name in names for name in join.vectors)
assert len(names)==len(entry["tests"])==report["passed"]
item.update(passed=report["passed"],arms=report["arms"],vector_groups=len(join.vectors))
print(report["passed"],"tests passed on",report["arms"])
for target in ["native64","wasm32"]:
    item,out=run(1,"verify-"+target,[laser,"verify","scene.lsrk","--lean","--target="+target])
    approved,total=map(int,re.search(r"(\d+)/(\d+) sites Lean-certified",out).groups())
    item.update(approved=approved,residual=total-approved)
    print(target,approved,"approved,",total-approved,"residual")
native()
item,out=run(2,"compare",["bash",src/"oracle/rust.sh","compare"])
item["matches"]=re.findall(r"^.* matched$",out,re.M)
item["stack_builds"]=re.findall(r"^.* strided visits indexed by Rust .*$",out,re.M)
item["sparse_builds"]=re.findall(r"^.* sparse IDs, four K updates in .*$",out,re.M)
assert item["sparse_builds"]
print(*item["sparse_builds"],sep="\n")
assert item["stack_builds"]
print(*item["stack_builds"],sep="\n")
assert item["matches"]
print(*item["matches"],sep="\n")
item,out=run(2,"early-returns",["bash",src/"oracle/rust.sh","skip"])
item["rejected"]=re.findall(r"^rejected early return (\w+)$",out,re.M)
assert item["rejected"]
print(out.strip())
run(1,"wasm-build",[laser,"build","scene.lsrk",*wasm_args,"-o","production.wasm"])
run(2,"wasm-replay",[laser,"build","replay.lsrk",*wasm_args,"-o","scene.wasm"])
item,out=run(1,"wasm-run",["node",src/"oracle/run.js",*join.vectors])
item["passed"]=int(re.search(r"(\d+) wasm32 tests passed",out).group(1))
assert item["passed"]>=len(join.vectors)
print(out.strip())
item,out=run(2,"sweep-inputs",["python3",src/"oracle/sweeps.py"])
item["samples"]=json.loads(out)
item,out=run(2,"mutation",["python3",src/"oracle/mutate.py"])
item["rejected"]=int(re.search(r"(\d+) mutations rejected",out).group(1))
item["executed"],item["reused"]=map(int,re.search(r"(\d+) executed, (\d+) reused",out).groups())
item["modules"]=dict(Counter(re.findall(r"^(\w+) \d+ FAIL test_scene_",out,re.M)))
print(out.strip())
results["standalone_checks_passed"]=True
rows=list(csv.DictReader((src/"coverage.csv").open()))
assert len({r["rust_path"] for r in rows})==len(rows)==46
tested = {"native_source":"ui","motion_source":"motion_source","shadow_source":"shadow_source","exgl_source":"exgl_source","layout_source":"emit","presented_stack":"positions","tier":"tiers","exgl":"exgl","codegen_layout":"layouts","motion":"wire","shadow":"wire",
          "native_build":"traits","entry_index":"tabs","pixel_grid":"placements","producer":"trace",
          "read":"apply","record_layout":"layouts","reorder_payload":"payload","revision":"keys",
          "row_pairs":"pairs","sides":"apply","snapshot":"apply","publication":"publication","authored_inert_work":"visits","symbol":"styles","text":"measure",
          "walk_stub":"roles","vector_build":"catalogue"}
results["row_vectors"]={}
assert sum(item["modules"].values())==item["rejected"]
for r in rows:
    path=Path(env["RUST_TREE"])/r["rust_path"]
    assert path.is_file() and path.read_bytes().count(b"\n")+1==int(r["rust_lines"]),path
    if r["rung"]=="2":
        backing=[Path(p).stem for p in r["k_paths"].split() if Path(p).stem in tested]
        assert backing and all(m in item["modules"] and tested[m] in results["vectors"] for m in backing),r
        groups=set(tested[m] for m in backing)
        if "row_pairs" in backing: groups.add("image_pairs")
        if "vector_build" in backing: groups.add("features")
        if "snapshot" in backing: groups.add("refresh")
        if "text" in backing: groups.add("rich")
        if "pixel_grid" in backing: groups.add("frames")
        if "read" in backing: groups.add("tabs")
        if "entry_index" in backing: groups.add("navigation")
        results["row_vectors"][r["rust_path"]]=sorted(groups)
    assert all((src/p).is_file() for p in r["k_paths"].split())
    assert int(r["rung"])<=2
results["coverage"]={k:Counter(r[k] for r in rows) for k in ("status","rung")}
results["rows"]={r["rust_path"]:int(r["rung"]) for r in rows if int(r["rung"])}
save()
status=integration()
save()
sys.exit(status)
