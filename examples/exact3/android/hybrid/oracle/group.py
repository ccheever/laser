"""One group, built from its release manifest and a disposable Rust package."""
from collections import Counter
import json
import os
from pathlib import Path
import platform
import re
import runpy
import struct
import shutil
import subprocess
import sys
import check as c
import combined
import bridge
import review
import integration

name = sys.argv[1]
mode = sys.argv[2] if len(sys.argv)>2 else "check"
root = c.ROOT / name
oracle = root / "oracle"
work = c.WORK
(work/"abi").mkdir(exist_ok=True)
inputs = combined.joined(work, [name])
program = (work/"hybrid.lsrk").read_text()
trace = work/"trace.txt"
vectors = oracle/"vectors.txt"
metrics = work/"metrics.txt"


def build():
    lean = {}
    for target, flags in [
        ("native",["--static-lib","libfields.a","--emit-abi","abi"]),
        ("wasm32",["--target=wasm32","-o","group.wasm"]),
    ]:
        out = c.run([c.LASER,"build","hybrid.lsrk","--release","--lean",*flags])
        print(out,flush=True)
        a,b = map(int,re.search(r"(?:LEAN )?(\d+)/(\d+)(?: CheckIr sites approved by Lean|\))",out).groups())
        lean[target] = dict(approved=a,residual=b-a)
    return lean


def harvest():
    tree = c.workspace()
    pkg = tree / "android/hybrid"
    trace.unlink(missing_ok=True)
    (work/"cache.log").unlink(missing_ok=True)
    (pkg/"src/ah_trace.rs").write_text((c.ROOT/"oracle/trace.rs").read_text())
    with (pkg/"src/lib.rs").open("a") as out:
        out.write("\npub mod ah_trace;\n")
    config = runpy.run_path(str(oracle/"setup.py"))
    args = config["prepare"](pkg, oracle)
    metrics.unlink(missing_ok=True)
    if (oracle/"native.rs").exists():
        (pkg/"src/ah_native.rs").write_text((oracle/"native.rs").read_text())
        with (pkg/"src/lib.rs").open("a") as out:
            out.write("\n#[cfg(test)] mod ah_native;\n")
    if mode in ("stress","bench"):
        args = ["--lib","ah_generated"]
    if mode in ("stress","bench"):
        args = ["--config","profile.test.package.exact-android.opt-level=3",*args]
    cmd = ["cargo","test","--offline","--locked","-p","exact-android",*c.FEATURES,*args]
    env = dict(os.environ,RUSTFLAGS=c.FLAGS,RUST_TEST_THREADS="1",AH_ABI=str(work/"abi"),
               AH_ADAPTER=str(work),AH_TRACE=str(trace),AH_CACHE_LOG=str(work/"cache.log"),AH_MODE=mode,AH_RESULTS=str(metrics))
    c.LOG.append(" ".join(cmd))
    counts = integration.suite(tree,cmd,env,work/"capture.log")
    if "trace_counts" in config and mode not in ("stress","bench"):
        counts["detail"]=config["trace_counts"](work)
    return counts


def replay():
    raw = bytearray()
    tags = Counter()
    lines = vectors.read_text().splitlines()
    body = (oracle/"replay.lsrk").read_text()
    release = program
    if mode=="mutant" and len(sys.argv)>3:
        focus = runpy.run_path(str(oracle/"setup.py"))["focus"]
        release,body,lines = focus(sys.argv[3],release,body,lines,root)
        shutil.copyfile(c.ROOT/"vendor/base/text.lsrk",work/"text.lsrk")
    for row in lines:
        tag,a,b = row.split()
        x,y = c.unhex(a),c.unhex(b)
        raw.extend(struct.pack("<3I",int(tag),len(x),len(y))+x+y)
        tags[tag]+=1
    assert raw
    driver = (c.ROOT/"oracle/group.lsrk").read_text().replace("GROUP",name)
    src = release+"\n"+c.literal("TRACES",raw)+body+"\n"+driver
    (work/"cases.lsrk").write_text(src)
    if mode=="mutant":
        # Run every exported test, including the complete captured trace.
        assert src.count("pub fn test_ah_")==src.count("@export_abi\npub fn test_ah_")
        c.run([c.LASER,"build","cases.lsrk","--release","--lean","--target=wasm32","--wasm-ld-arg=-zstack-size=524288","-o","cases.wasm"])
        c.run(["node",str(c.ROOT/"oracle/group.js"),name,"all"])
        return
    report = json.loads(c.run([c.LASER, "test", "cases.lsrk", "--pilot-fuel", "200000000",
                               "--native-timeout-ms", "3600000", "--json"]))
    assert report["ok"] and report["passed"] > 0 and not report["entry_errors"]
    entry, = report["entries"]
    assert entry["path"] == "cases.lsrk" and entry["status"] == "complete"
    assert report["arms"] == ["native-o3", "native-asan-ubsan", "pilot"]
    passed = report["passed"]
    assert len(entry["tests"]) == passed and all(t["status"] == "passed" for t in entry["tests"])
    return dict(vectors=sum(tags.values()),cases=tags,tests=passed,arms=3),src


def main():
    if mode in ("replay","mutant"):
        replay()
        return
    version = c.run([c.LASER, "--version"])
    assert "git=" + os.environ["K_PIN"] in version, version
    lean = build()
    if mode=="build":
        return
    config = runpy.run_path(str(oracle/"setup.py"))
    if config.get("FLAGS"):
        c.FLAGS+=" "+config["FLAGS"]
    c.FEATURES=[*c.FEATURES,*config.get("FEATURES",[])]
    if mode=="faults":
        review.directed(c,replay()[1],config["CHANGES"])
        return
    if mode=="adapter":
        print(bridge.exercise(c,name,config["TARGETS"]))
        return
    counts = harvest()
    if mode=="capture":
        print(trace)
        return
    native = {}
    if (oracle/"native.rs").exists() and mode!="bench":
        for row in metrics.read_text().splitlines():
            label,n,*details=row.split()
            assert int(n)>=1_000_000
            native[label]=[int(n),*map(int,details)]
        assert native
    if mode in ("stress","bench"):
        print(metrics.read_text())
        return
    if trace.read_bytes()!=vectors.read_bytes():
        raise SystemExit("inspect changed trace at "+str(trace))
    info,src = replay()
    c.run([c.LASER,"build","cases.lsrk","--target=wasm32","--release","--lean",*config.get("WASM_TEST_FLAGS",[]),"-o","cases.wasm"])
    c.run(["node",str(c.ROOT/"oracle/group.js"),name])
    adapter=bridge.exercise(c,name,config["TARGETS"]) if "install" in config else {}
    c.release_workspace()
    faults=review.directed(c,src,config["CHANGES"])
    mechanical=review.audit(c,name,mode=="audit")
    result = dict(adapter=adapter,mechanical=mechanical,faults=faults,compiler=os.environ["K_PIN"],exact3=os.environ["EXACT3_PIN"],
                  rustc=c.run(["rustc","--version"]).strip(),host=platform.platform(),
                  reference=counts,native=native,inputs=inputs,rung1=lean,replay=info,wasm=info["vectors"],
                  commands=c.LOG)
    if "provider_evidence" in config:
        result["provider"]=config["provider_evidence"](work)
    if (oracle/"contracts.py").exists():
        result["contracts"] = runpy.run_path(str(oracle/"contracts.py"))["verify"](c, oracle)
    (root/"evidence.json").write_text(json.dumps(result,indent=2)+"\n")


if __name__=="__main__":
    main()
