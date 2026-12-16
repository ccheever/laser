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


def run(args, name, *, cwd=root, group=None, extra=None, unset=()):
    env = {**os.environ, **(extra or {})}
    for var in unset:
        env.pop(var, None)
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


def stage_interfaces():
    # A public Arena helper in the root would become an invalid Wasm export.
    # Keep the published bodies together behind the root's real imports.
    with Path("SEAMS.tsv").open() as f:
        names = [r["seam"] for r in csv.DictReader(f, delimiter="\t") if r["state"] != "open"]
    files = [Path("shared", name+".lsrk") for name in names]
    actual = {p for p in Path("shared").glob("*.lsrk") if not p.name.endswith("_tests.lsrk")}
    if len(files) != len(set(files)) or set(files) != actual:
        raise SystemExit("SEAMS.tsv must list each published shared source exactly once")
    imports = set()
    bodies = []
    for path in files:
        body = path.read_text()
        for line in re.findall(r'^from "shared\.lsrk" import (.+)$', body, re.M):
            imports.update(line.split(", "))
        body = re.sub(r'^from "shared\.lsrk" import .+$', "", body, flags=re.M)
        bodies.append("// "+str(path)+"\n"+body)
    header = 'from "shared.lsrk" import '+", ".join(sorted(imports))+"\n" if imports else ""
    (S/"interfaces.lsrk").write_text(header+"\n".join(bodies))
    shutil.copyfile("shared.lsrk", S/"shared.lsrk")
    return {p.stem: seams.sha(p) for p in files}


def compile_target(target, output, magic, options, log):
    # A warm directory must not make a missing output look successful.
    output.unlink(missing_ok=True)
    text = run([laser, "build", S/"vulkan.lsrk", "--target="+target, "--release", "--lean",
                *options, output], log)
    match = re.search(r"\bLEAN (\d+)/(\d+)", text)
    if not match or not output.is_file():
        raise SystemExit(f"{target} build missing Lean result or {output.name}")
    with output.open("rb") as f:
        if f.read(len(magic)) != magic or not f.read(1):
            raise SystemExit(f"invalid {target} output {output.name}")
    print(text.splitlines()[0], flush=True)
    return list(map(int, match.groups()))


def build(rows):
    groups = [row["group"] for row in rows]
    manifests = {p.parent.name for p in Path(".").glob("*/join.txt")}
    if len(groups) != len(set(groups)) or set(groups) != manifests:
        raise SystemExit("GROUPS.tsv must list each production manifest exactly once")
    shared = stage_interfaces()
    parts = {}
    files = []
    order = []
    for item in rows:
        group = item["group"]
        folder = Path(group)
        join = folder/"join.txt"
        if not join.is_file():
            raise SystemExit(f"missing production manifest {join}")
        order.append(group)
        for key,source in providers(group):
            parts.setdefault(key,source)
        for name in join.read_text().splitlines():
            if not name.strip() or name.startswith("#"):
                continue
            path = folder/name
            if not path.resolve().is_relative_to(folder.resolve()) or path.suffix != ".lsrk" or path in files:
                raise SystemExit(f"invalid or duplicate production source {path}")
            files.append(path)
        missing = set(folder.glob("*.lsrk")) - set(files)
        if missing:
            raise SystemExit(f"{join} omits {sorted(map(str, missing))}")
    if not files:
        raise SystemExit("empty production graph")
    bodies = []
    for path in files:
        body = re.sub(r'^from "[^"]+\.lsrk" import [^\n]+$',"",path.read_text(),flags=re.M)
        bodies.append("// "+str(path)+"\n"+body)
    source = "\n\n".join([*parts.values(),*bodies])+"\n"
    types = re.findall(r"^pub record (\w+):",Path("shared.lsrk").read_text(),re.M)
    code = re.sub(r'//[^\n]*|"(?:[^"\\]|\\.)*"',"",source)
    identifiers = set(re.findall(r"\b\w+\b", code))
    used = [t for t in types if t in identifiers]
    # The inferred return type of gv_submit_error must be in scope too.
    used = list(dict.fromkeys(["GvSubmitError", *used]))
    public = re.findall(r"^pub (?:fn|record) (\w+)", (S/"interfaces.lsrk").read_text(), re.M)
    symbols = [name for name in public if name in identifiers]
    source = ('from "interfaces.lsrk" import '+", ".join(symbols)+"\n"+
              'from "shared.lsrk" import '+", ".join(used)+"\n"+source)
    (S/"vulkan.lsrk").write_text(source)
    print(f"Joining {len(files)} sources from {len(order)} group manifests and "
          f"{len(shared)} shared modules with shared.lsrk", flush=True)
    native = compile_target("native64", S/"libvulkan.a", b"!<arch>\n",
                            ["--emit-abi", S/"abi", "--static-lib"], "joined")
    wasm = compile_target("wasm32", S/"vulkan.wasm", b"\0asm\1\0\0\0", ["-o"], "joined-wasm")
    return dict(wasm_lean=wasm, shared=shared, order=order, sources=list(map(str, files)),
                providers=list(parts), approved=native[0], sites=native[1],
                sha256=seams.sha(S/"vulkan.lsrk"), interfaces_sha256=seams.sha(S/"interfaces.lsrk"),
                schema_sha256=seams.sha(S/"shared.lsrk"))


def fleet_build(rows):
    # Exercise the fleet's public entry point once and replay its artifacts.
    # A previous check could pass even when check.sh didn't accept "build".
    report = S/"build.json"
    report.unlink(missing_ok=True)
    output = run(["./check.sh", "build"], "production",
                 unset=("LANE_ROOT", "RUST_TREE", "EXACT3_BASE"))
    print(output, end="", flush=True)
    if not report.is_file():
        raise SystemExit("fleet build did not produce a fresh build.json")
    result = json.loads(report.read_text())
    combined = result["joined"]
    if combined["order"] != [r["group"] for r in rows]:
        raise SystemExit("fleet build skipped or reordered Vulkan groups")
    builds = result["commands"]
    if len(builds) != 2:
        raise SystemExit("expected only native64 and wasm32 production builds")
    for entry, target in zip(builds, ("native64", "wasm32")):
        args = entry["command"].split()
        if (entry["exit"] or args[:3] != ["$LASER", "build", "$JOIN/vulkan.lsrk"]
                or not {"--lean", "--release", "--target="+target}.issubset(args)):
            raise SystemExit(f"unexpected {target} production command {entry}")
    commands.extend(builds)
    return combined


def combine(rows):
    schema = generate(S)
    assert schema["records"]>=64
    result = json.loads(run([laser,"test",S/"consumer.lsrk","--json"],"schema"))
    laser_report.check(result,S/"consumer.lsrk")
    assert result["ok"] and result["passed"]==schema["records"] and len(result["arms"])==3
    schema.update(passed=result["passed"],arms=result["arms"])
    run([laser,"build",S/"consumer.lsrk","--target=native64","--release","--lean"],"schema_native64",cwd=S)
    combined = fleet_build(rows)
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
    combined.update(wasm_results=actual, wasm_runtime=flow, wasm_requests=requests, schema=schema)
    return combined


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
    if sys.argv[1:] == ["build"]:
        report = S/"build.json"
        report.unlink(missing_ok=True)
        joined = build(rows)
        report.write_text(json.dumps(dict(joined=joined, commands=commands), indent=2)+"\n")
        return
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
