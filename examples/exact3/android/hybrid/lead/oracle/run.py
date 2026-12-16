"""Build only the published field inputs and their actual providers."""
from collections import Counter
import json
import os
from pathlib import Path
import platform
import re
import shutil
import sys
import subprocess

root = Path.cwd()
oracle = root / "oracle"
sys.path.insert(0,str(root.parent/"oracle"))
import check as c
import combined
import mutations
import capture
import integrate
import sweep_fields
import sweep_windows

work = c.WORK
vectors = (oracle/"vectors.txt").read_text()


def release():
    combined.ROOT = root.parent
    paths = combined.joined(work, ["lead"])
    for name in paths:
        path = root.parent/name
        if path.parent != root.parent/"vendor/scene":
            shutil.copyfile(path, work/path.name)
    source = root.parents[2]/"scene/bytes.lsrk"
    assert source.read_bytes()==(root.parent/"vendor/scene/bytes.lsrk").read_bytes()
    with (work/"hints.lsrk").open("a") as sink:
        sink.write(source.read_text())
    (work/"abi").mkdir(exist_ok=True)
    return paths


def test(name):
    result = json.loads(c.run([c.LASER,"test",name,"--json"]))
    assert result["ok"] and result["passed"]>0
    assert [e["path"] for e in result["entries"]]==[name]
    assert all(e["status"]=="complete" for e in result["entries"])
    return result["passed"]


def replay():
    tables = encode()
    headers = []
    code = []
    for path in sorted(oracle.glob("*_test.lsrk")):
        for line in path.read_text().splitlines():
            (headers if line.startswith("from ") else code).append(line)
    constants = [c.literal(key, data) for key,data in tables.items()]
    (work/"replay.lsrk").write_text("\n".join(headers + constants + code) + "\n")
    results = dict(arms=3, vectors=Counter(line[0] for line in vectors.splitlines()),
                   tests=test("replay.lsrk"))
    wasm = c.run(["node", str(oracle/"wasm.js"), str(oracle/"vectors.txt")])
    results["wasm"] = int(wasm)
    assert results["wasm"] == sum(results["vectors"].values())
    body = (oracle/"windows.lsrk").read_text().replace("// SOURCE", c.literal("R", tables["R"]))
    (work/"window_cases.lsrk").write_text(body)
    results["window_tests"] = test("window_cases.lsrk")
    c.run([c.LASER,"build","window_cases.lsrk","--release","--lean","--target=wasm32","-o","cases.wasm"])
    c.run(["node",str(root.parent/"oracle/group.js"),"windows","all"])
    return results

def encode():
    import struct
    tables = {"T":bytearray(), "U":bytearray(), "H":bytearray(), "R":bytearray()}
    for line in vectors.splitlines():
        tag, *items = line.split()
        buf = tables[tag]
        if tag == "T":
            buf.extend(struct.pack("<17I", *map(int, items)))
        if tag == "R":
            def state(fields):
                texts = list(map(c.unhex, fields[:4]))
                header = bytes([*map(len,texts), int(fields[3]!="!"), *map(int,fields[4:])])
                return header, b"".join(texts)
            text = c.unhex(items[3])
            before, old = state(items[4:11])
            after, new = state(items[11:])
            row = bytes([*map(int,items[:3]),len(text)]) + before + after + text + old + new
            buf.extend(struct.pack("<I", len(row)) + row)
        if tag == "H":
            data, want = map(c.unhex, items[3:])
            assert len(data) % 44 == 0
            buf.extend(struct.pack("<5I", *map(int, items[:3]), len(data)//4, len(want)) + data + want)
        if tag == "U":
            units, want = map(c.unhex, items)
            n = 0xffffffff if items[1]=="!" else len(want)
            buf.extend(struct.pack("<II", len(units), n) + units + want)
    return tables


def compare(tree,mode):
    shutil.copyfile(oracle/"compare.rs",tree/"android/hybrid/examples/compare.rs")
    env = dict(os.environ, RUSTFLAGS=c.FLAGS, AH_ABI=str(work/"abi"), CARGO_PROFILE_DEV_DEBUG="0")
    output = c.run(["cargo","rustc","--jobs","1","--profile","dev","--offline","--locked","--message-format=json",
                    "--config","profile.dev.package.exact-android.opt-level=3",
                    "-p","exact-android",*c.FEATURES,"--example","compare","--",
                    "-L", str(work), "-l", "static=fields"],tree,env=env)
    binary, = [r["executable"] for r in map(json.loads,output.splitlines())
               if r.get("executable") and r["target"]["name"]=="compare"]
    samples = c.run([binary, mode])
    print(samples,flush=True)
    if mode=="bench":
        rows = [line.split() for line in samples.splitlines()]
        assert len(rows)==9 and all(r[:2]==["pack","1000000"] and len(r)==8 for r in rows), samples
        (work/"bench.tsv").write_text(samples)
        return
    results = {name:[int(n),int(count)] for name,n,count in map(str.split,samples.splitlines())}
    assert set(results)=={"traits","hints","utf16","reconcile"}
    assert all(n>=1_000_000 for n,count in results.values())
    return results


def main():
    mode = sys.argv[1] if len(sys.argv)>1 else "check"
    assert mode in ("check","audit","build","replay","bench","capture","integrate","faults")
    compiler = c.run([c.LASER,"--version"]).strip()
    pin = re.search("git=([0-9a-f]{40})",compiler)[1]
    assert pin==os.environ["K_PIN"]
    report = dict(compiler=pin,exact3=os.environ["EXACT3_PIN"],host=platform.platform(),
                  rustc=c.run(["rustc","--version"]).strip(),commands=c.LOG,
                  rustflags=c.FLAGS,package_cfg="exact_native_views exact_local_calls")
    report["release_inputs"] = release()
    report["rung1"] = c.build()
    if mode=="build":
        return
    if mode=="bench":
        tree = c.workspace()
        shutil.copystat(oracle/"adapter/build.rs",tree/"android/hybrid/build.rs")
        return compare(tree,mode)
    report["rung2"] = replay()
    print(report["rung2"],flush=True)
    if mode=="replay":
        return
    if mode=="faults":
        return faults(report)
    if mode=="integrate":
        print(integrate.run(c.workspace()))
        return
    tree = c.workspace()
    # Restoring the original timestamps on unchanged files prevents
    # Cargo from rebuilding the optimized library on every capture.
    for src, dst in [("adapter/build.rs","build.rs"), ("harvest.rs","examples/harvest.rs")]:
        shutil.copystat(oracle/src,tree/"android/hybrid"/dst)
    actual = c.run(["cargo","run","--jobs","1","--profile","test","--offline","--locked",
                    "-p","exact-android",*c.FEATURES,"--example","harvest"], tree,
                   env=dict(os.environ,RUSTFLAGS=c.FLAGS))
    (work/"actual.txt").write_text(actual)
    if actual!=vectors:
        raise SystemExit("Rust vectors changed. Inspect $TMPDIR/actual.txt")
    capture.capture(tree)
    report["cases"] = capture.replay()
    print(report["cases"],flush=True)
    if mode=="capture":
        return
    users = c.run(["cargo","tree","--offline","--locked","--workspace","-i","exact-android",
                   "--depth","1"],tree)
    assert users.startswith("exact-android ")
    report["workspace_dependents"] = len(users.strip().splitlines())-1
    report["native"] = compare(tree,"compare")
    report["integration"] = integrate.run(tree)
    c.release_workspace()
    faults(report)
    report["mechanical"] = mechanical(mode)
    assert report["workspace_dependents"]==0, "new dependent requires integration"
    report["rung3"] = dict(established=False,reason="no dependent of exact-android in the pinned workspace")
    report["commands"] = [s.replace(str(root.parent), "$ROOT/..") for s in c.LOG]
    (root/"evidence.json").write_text(json.dumps(report,indent=2)+"\n")
    print("verified",report["rung2"],report["integration"])


def refuse(module, changes, program):
    path = work/(module+".lsrk")
    text = path.read_text()
    rejected = []
    try:
        for before, after in changes:
            assert text.count(before)==1, before
            path.write_text(text.replace(before,after))
            cmd = [c.LASER,"test",program,"--json"]
            c.LOG.append(f"$LASER test {program} --json changing {module} {before}")
            result = subprocess.run(cmd,cwd=work,capture_output=True,text=True)
            log = work/f"{module}-{len(rejected)}.json"
            log.write_text(result.stdout)
            assert result.returncode==1, (before,result.stderr)
            outcome = json.loads(result.stdout)
            assert outcome["failed"]>0 and not outcome["entry_errors"], (before,outcome)
            assert [e["status"] for e in outcome["entries"]]==["complete"]
            rejected.append([module,before,after])
            print("replay refused",module,before,flush=True)
    finally:
        path.write_text(text)
    return rejected


def faults(report):
    report["directed"] = []
    original = (work/"replay.lsrk").read_text()
    tables = encode()
    try:
        # Keep each fault attached to its own table. The other tables
        # and readers are independent and run in the full replay.
        for module, tag in [("traits","T"),("hints","H"),("utf16","U"),("reconcile","R")]:
            lines = (oracle/(module+"_test.lsrk")).read_text().splitlines()
            lines.insert(1, c.literal(tag,tables[tag]))
            (work/"replay.lsrk").write_text("\n".join(lines)+"\n")
            test("replay.lsrk")
            changes = [(a,b) for name,a,b in mutations.FAULTS if name==module]
            report["directed"].extend(refuse(module,changes,"replay.lsrk"))
    finally:
        (work/"replay.lsrk").write_text(original)
    changes = [
        ("if final_window or","if false or"),
        ("differences=prior","differences=0"),
        ("if checked: return 2","if checked: return 1"),
        ("if full: header[5]=0","if full: header[5]=ceiling"),
        ("state[5]=0","state[5]=ceiling"),
        ("if header[4]==0","if header[4]!=0"),
        ("sent[0]=1","sent[0]=2"),
    ]
    report["directed"].extend(refuse("windows",changes,"window_cases.lsrk"))


def mechanical(mode):
    recorded = oracle/"mechanical"
    summary = json.loads((recorded/"audit.json").read_text()) if (recorded/"audit.json").exists() else {}
    if mode=="audit" or summary.get("sha256")!=sweep_fields.identity():
        c.LOG.append("python3 oracle/sweep_fields.py")
        summary = sweep_fields.run(work)
    else:
        assert sweep_fields.audit(recorded)==summary
    summary["windows"] = sweep_windows.audit(mode=="audit")
    summary["reproduce"] = "./check.sh audit"
    summary["commands"] = [
        f"""kmutate lead/{name}.lsrk --root . --max 10000 --jobs 2 --run 'ulimit -t 25 && CARGO_TARGET_DIR="$KMUTATE_ROOT/target" ./check.sh replay {name}'"""
        for name in sweep_fields.sweep.TRIALS
    ] + ["""kmutate windows.lsrk --root . --max 10000 --jobs 1 --run 'ulimit -t 25 && "$LASER" build window_cases.lsrk --release --lean --target=wasm32 -o cases.wasm && node group.js windows all'"""]
    return summary


if __name__=="__main__":
    main()
