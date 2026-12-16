"""Check each available writer, then link the declared production sources in DAG order."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import shutil
import sys

from schema import generate
import seams, laser_report
from inventory import combined_coverage

S = Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"vulkan_join"
S.mkdir(parents=True,exist_ok=True)
laser = os.environ["LASER"]
commands = []
root = Path.cwd()


def run(args, name, *, cwd=root, group=None, extra=None):
    env = {**os.environ, **(extra or {})}
    if group:
        for var in ("S","TMPDIR"):
            env.pop(var,None)
        temp = S/("tmp_"+group)
        temp.mkdir(exist_ok=True)
        env["TMPDIR"] = str(temp)
    cmd = " ".join(map(str,args)).replace(str(S),"$JOIN").replace(laser,"$LASER")
    cmd = cmd.replace(os.environ["CARGO_TARGET_DIR"],"$CARGO_TARGET_DIR")
    print(cwd.name,cmd,flush=True)
    with (S/(name+".log")).open("w") as log:
        proc = subprocess.run(args,stdout=log,stderr=subprocess.STDOUT,cwd=cwd,env=env)
    output = (S/(name+".log")).read_text()
    commands.append(dict(directory=group or ("$JOIN" if cwd==S else str(cwd.relative_to(root))),command=cmd,exit=proc.returncode))
    if proc.returncode:
        print(output[-3500:],file=sys.stderr)
        raise SystemExit(proc.returncode)
    return output


def providers(group):
    # One copy per dependency even if several groups consume it.
    if group=="core":
        table = Path("vendor/device/table.lsrk").read_text()
        at = table.index("pub fn gd_has(")
        yield "base/006/radix",Path("vendor/base/006/radix.lsrk").read_text()
        yield "device/gd_has",table[at:table.index("\n\n",at)]
    if group=="admission":
        yield "device/types",Path("vendor/device/types.lsrk").read_text()
    if group=="workers":
        names = Path("vendor/manifest/bytes.lsrk").read_text().splitlines()
        yield "manifest/space",next(line for line in names if line.startswith("const GM_SPACE:"))
        yield "manifest/hash",Path("vendor/manifest/hash.lsrk").read_text().split("\n// Opaque continuation",1)[0]


def combine(rows):
    schema = generate(S)
    assert schema["records"]>=64
    result = json.loads(run([laser,"test",S/"consumer.lsrk","--json"],"schema"))
    laser_report.check(result,S/"consumer.lsrk")
    assert result["ok"] and result["passed"]==schema["records"] and len(result["arms"])==3
    schema.update(passed=result["passed"],arms=result["arms"])
    run([laser,"build",S/"consumer.lsrk","--target=native64","--release","--lean"],"schema_native64",cwd=S)
    parts = {}
    files = []
    order = []
    for item in rows:
        group = item["group"]
        folder = Path(group)
        if not folder.is_dir():
            continue
        join = folder/"join.txt"
        if not join.exists():
            # An oracle-only group may have no production K.
            assert not list(folder.glob("*.lsrk")),f"{group} needs a join.txt for its production sources"
            continue
        order.append(group)
        for key,source in providers(group):
            parts.setdefault(key,source)
        for name in join.read_text().splitlines():
            if not name.strip() or name.startswith("#"):
                continue
            path = folder/name
            assert path.resolve().is_relative_to(folder.resolve()) and path.suffix==".lsrk"
            assert path not in files
            files.append(path)
    bodies = []
    for path in files:
        body = re.sub(r'^from "[^"]+\.lsrk" import [^\n]+$',"",path.read_text(),flags=re.M)
        bodies.append("// "+str(path)+"\n"+body)
    source = "\n\n".join([*parts.values(),*bodies])+"\n"
    types = re.findall(r"^pub record (\w+):",Path("shared.lsrk").read_text(),re.M)
    code = re.sub(r'//[^\n]*|"(?:[^"\\]|\\.)*"',"",source)
    used = [t for t in types if re.search(r"\b"+t+r"\b",code)]
    source = 'from "shared.lsrk" import '+", ".join(used)+"\n"+source
    seams.stage(S)
    source=source.replace('from "shared.lsrk" import ', 'from "shared.lsrk" import GvSubmitError, ', 1)
    source='from "native_result.lsrk" import gv_native_error, gv_native_lost, gv_submit_error\n'+source
    if "adapter/probe.lsrk" in map(str,files):
        source='from "adapter.lsrk" import GvAdapterCandidate, gv_adapter_best\n'+source
    if "adapter/lifetime.lsrk" in map(str,files):
        source='from "context.lsrk" import GvContextLease, gv_context_can_release\n'+source
    if "adapter/runtime.lsrk" in map(str,files):
        source='from "provider.lsrk" import GvProviderCall, gv_provider_accept\n'+source
    (S/"vulkan.lsrk").write_text(source)
    out = run([laser,"build",S/"vulkan.lsrk","--lean","--release","--emit-abi",S/"abi",
               "--static-lib",S/"libvulkan.a"],"joined")
    print(out.splitlines()[0],flush=True)
    match = re.search(r"LEAN (\d+)/(\d+)",out)
    assert match and (S/"libvulkan.a").stat().st_size>0
    wasm=run([laser,"build",S/"vulkan.lsrk","--target=wasm32","--release","--lean","-o",S/"vulkan.wasm"],"joined-wasm")
    stats=list(map(int,re.search(r"LEAN (\d+)/(\d+)",wasm).groups()))
    actual=int(run(["node","adapter/oracle/render.cjs",S/"vulkan.wasm","adapter/oracle/native-vectors"],"joined-render"))
    assert actual==len(Path("adapter/oracle/native-vectors").read_bytes().splitlines())
    flow=int(run(["node","adapter/oracle/runtime.cjs",S/"vulkan.wasm","adapter/oracle/runtime-vectors"],"joined-runtime"))
    assert flow==Path("adapter/oracle/runtime-vectors").read_text().count("step ")
    requests={}
    for name in ("submit","rules","lifetime","probe","model","audit","note","device","instance","bootstrap","dispatch"):
        vectors=Path("adapter/oracle")/(name+"-vectors")
        count=int(run(["node","adapter/oracle/driver.cjs",S/"vulkan.wasm",vectors,"gv_"+name+"_next"],"joined-"+name))
        assert count==vectors.read_text().count("step ")
        requests[name]=count
    return dict(wasm_lean=stats,wasm_results=actual,wasm_runtime=flow,wasm_requests=requests,shared={n:seams.sha(S/(n+".lsrk")) for n in seams.inventory()},order=order,sources=list(map(str,files)),providers=list(parts),schema=schema,
                approved=int(match[1]),sites=int(match[2]),sha256=hashlib.sha256(source.encode()).hexdigest())


def exercise_archive(checks):
    # Link the worker test adapter against the combined archive. A group
    # archive cannot satisfy this test if the joint export was omitted.
    target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
    worker=target/"vulkan_workers"
    core=target/"vulkan_core"
    bridge=S/"libworker_bridge.rlib"
    run(["rustc","--edition=2024","--crate-type=rlib","--crate-name","worker_bridge",
         S/"abi/vulkan.rs","-L",f"native={S}","-lstatic=vulkan","-o",bridge],"archive-bridge")
    run(["rustc","--edition=2024","--test",worker/"overlay/src/lib.rs","--cfg",'feature="surface-tests"',
         "--extern",f"worker_bridge={bridge}","-o",S/"archive-tests"],"archive-threads")
    log=run([S/"archive-tests","--test-threads=1"],"archive-test",
            extra={"GV_TRACES":str(S/"archive-traces")})
    assert (S/"archive-traces").read_bytes()==Path("workers/oracle/traces").read_bytes()
    passed=int(re.search(r"test result: ok\. (\d+) passed",log)[1])
    assert passed==checks["workers"]["threads"]
    result=dict(threads=passed,android="target unavailable")
    data=json.loads(Path("evidence.json").read_text())["integration"]["android"]
    if not isinstance(data,dict):
        return result
    # The core checker left a private copy of the whole Exact3 workspace.
    # Install the three additional worker adapters only in that copy.
    triple=data["target"]
    tree=core/"overlay"
    source=tree/"gpu/vulkan/src"
    for name in ("thread_join","kept"):
        shutil.copyfile(f"workers/oracle/adapter/{name}.rs",source/(name+".rs"))
    original=(Path(os.environ["RUST_TREE"])/"gpu/vulkan/src/cache.rs").read_text()
    report=original[original.index("#[derive(Clone, Debug"):original.index("impl PipelineCacheReport")]
    tests=original[original.index("#[cfg(test)]\n#[path"):]
    (source/"cache.rs").write_text(Path("workers/oracle/adapter/cache.in").read_text()+"\n"+report+tests)
    meta=S/"libworker_bridge.rmeta"
    run(["rustc","--target",triple,"--edition=2024","--crate-type=rlib","--crate-name","worker_bridge",
         "--emit=metadata",S/"abi/vulkan.rs","-o",meta],"archive-android-bridge")
    flags=f"--extern=gv_bridge={core}/libgv_bridge.rmeta --extern=worker_bridge={meta} -Ldependency={core} -Ldependency={S}"
    env={"CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS":flags}
    cargo=["cargo","check","--offline","--locked","--target",triple]
    for workspace,package,options in [
            ("gpu","exact-gpu-vulkan",["--features","frame-pacing,runtime-creation,borrowed-presentation"]),
            ("game","exact-game-android",["--lib"]),
            ("game","exact-game-android-surface-ffi",["--tests"])]:
        run([*cargo,"--manifest-path",tree/workspace/"Cargo.toml","-p",package,*options],
            "archive-"+package,extra=env)
    result["android"]=dict(target=triple,executed=False,adapters=["kept","thread_join","cache"],
                           interfaces=["exact-gpu-vulkan","exact-game-android --lib","exact-game-android-surface-ffi --tests"])
    return result


def adapter_reports(folder):
    counts = {}
    for name in ("native","runtime","submit","rules","lifetime","probe","model","audit","note","device","instance","bootstrap","dispatch"):
        report = folder/(name+"-evidence.json")
        data = json.loads(report.read_text())
        assert data["compiler"]==os.environ["K_PIN"] and data["exact3"]==os.environ["EXACT3_PIN"]
        assert data["sha256"]==seams.sha(folder/"oracle"/(name+"-vectors"))
        replay = data["replay"]
        assert replay["tests"]==replay["wasm"]>0
        controls = data["controls"]
        damaged = 2 if name=="native" else sum(map(len,controls.values()))
        assert sum(c["exit"]!=0 for c in data["commands"])==damaged
        counts[name] = dict(evidence_sha256=seams.sha(report),lean=data["lean"],
                            tests=replay["tests"],controls=damaged,
                            comparisons=replay.get("requests",replay.get("vectors")))
    return counts


def main():
    with open("GROUPS.tsv") as f:
        rows = list(csv.DictReader(f,delimiter="\t"))
    full = sys.argv[1:]==["check"]
    checks = {}
    failures = []
    for row in rows:
        group = row["group"]
        path = Path(group)
        if not path.is_dir():
            checks[group]="not landed"
            continue
        if not full:
            checks[group]="joined only"
            continue
        try:
            if group=="core":
                run(["python3","oracle/check.py","check"],"core")
                evidence=Path("evidence.json")
            else:
                assert (path/"check.sh").is_file(),f"missing {path}/check.sh"
                # A checker may regenerate tracked evidence. Keep another
                # writer's checkout clean and preserve sibling paths.
                working = root
                if row["state"]!="lead":
                    working = S/"checkout"/"examples/exact3/gpu/vulkan"
                    if working.exists():
                        shutil.rmtree(working)
                    shutil.copytree(root,working,ignore=shutil.ignore_patterns("__pycache__","target",".git"))
                run(["./check.sh"],group,cwd=working/path,group=group)
                evidence=working/path/"evidence.json"
            checks[group]=dict(exit=0)
            raw=evidence.read_bytes()
            observed=json.loads(raw)
            assert observed["compiler"]==os.environ["K_PIN"] and observed["exact3"]==os.environ["EXACT3_PIN"]
            checks[group].update(evidence_sha256=hashlib.sha256(raw).hexdigest(),
                                 lean=observed.get("rung1",observed.get("lean")))
            if group!="corpus":
                replay=observed["rung2" if group in ("workers","core") else "replay"]
                checks[group]["tests"]=replay["tests"]
            if group=="adapter":
                checks[group]["additional"]=adapter_reports(working/path)
            if group=="workers":
                worker=S.parent/"vulkan_workers"
                laser_report.check(json.loads((worker/"test.log").read_text()),worker/"replay.lsrk")
                checks[group]["threads"]=observed["native"]["passed_per_side"]
            if row["state"]=="open":
                # Preserve each writer's ledger and evidence. Save our actual run separately.
                copy=S/"reports"/(group+".json")
                copy.parent.mkdir(exist_ok=True)
                copy.write_bytes(raw)
        except (AssertionError,SystemExit,OSError) as err:
            failures.append(f"{group}: {err}")
            checks[group]=dict(error=str(err))
    combined = combine(rows)
    if not full:
        print(json.dumps(combined_coverage(rows,checks)))
    if failures:
        sys.exit("\n".join(failures))
    if full:
        totals = checks["adapter"]["additional"]
        for name, count in {"native":combined["wasm_results"],"runtime":combined["wasm_runtime"],
                            **combined["wasm_requests"]}.items():
            assert count==totals[name]["comparisons"]
        if "workers" in combined["order"]:
            combined["archive_tests"]=exercise_archive(checks)
        data = dict(exact3=os.environ["EXACT3_PIN"],compiler=os.environ["K_PIN"],
                    groups=checks,coverage=combined_coverage(rows,checks),joined=combined,commands=commands)
        Path("combined-evidence.json").write_text(json.dumps(data,indent=2)+"\n")


if __name__=="__main__":
    main()
