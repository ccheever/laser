"""Check each available writer, then link the declared production sources in DAG order."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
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
    for path in files:
        shutil.copyfile(path, S/path.name)
    shutil.copyfile("shared.lsrk", S/"shared.lsrk")
    return {p.stem: seams.sha(p) for p in files}


IMPORT = re.compile(r'from "(\w+\.lsrk)" import (.+)')
WORKER_OWNER = ("compiler", "handoff", "warm_queue", "compiler_owner")


def worker_archive():
    # Use the writer's production recipe. The persistent session ABI is
    # emitted only in owner mode, which does not take an explicit target.
    dest = S/"worker"
    dest.mkdir(exist_ok=True)
    try:
        os.chdir("workers")
        recipe = runpy.run_path("oracle/owner.py")
        recipe["stage"](dest)
        args = recipe["assemble"](dest, dest)
    finally:
        os.chdir(root)
    output = dest/"libgvcompiler.a"
    output.unlink(missing_ok=True)
    print(run(args, "worker-owner"), end="", flush=True)
    if not output.read_bytes().startswith(b"!<arch>\n") or not (dest/"ownerabi/gvcompiler.rs").is_file():
        raise SystemExit("missing native worker session archive or binding")
    return seams.sha(dest/"gvcompiler.lsrk")


def group_files(folder):
    manifests = [folder/"join.txt"]
    if folder.name == "admission":
        manifests.append(folder/"owner.txt")
    for manifest in manifests:
        for name in manifest.read_text().splitlines():
            if name.strip() and not name.startswith("#"):
                yield manifest.parent/name
    if folder.name == "workers":
        for unit in WORKER_OWNER:
            yield folder/"owner"/(unit+".lsrk")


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
        for path in group_files(folder):
            if not path.resolve().is_relative_to(folder.resolve()) or path.suffix != ".lsrk" or path in files:
                raise SystemExit(f"invalid or duplicate production source {path}")
            files.append(path)
        missing = (set(folder.glob("*.lsrk")) | set((folder/"owner").glob("*.lsrk"))) - set(files)
        if missing:
            raise SystemExit(f"{join} omits {sorted(map(str, missing))}")
    if not files:
        raise SystemExit("empty production graph")
    imports = {"native_result.lsrk": {"gv_native_error", "gv_native_lost", "gv_submit_error"},
               "shared.lsrk": {"GvSubmitError"}}
    bodies = []
    for path in files:
        body = []
        for line in path.read_text().splitlines(keepends=True):
            match = IMPORT.fullmatch(line.strip())
            if not match:
                body.append(line)
                continue
            module, names = match.groups()
            # Windows uses a local alias to avoid its own surface.lsrk.
            if path.parent == Path("windows") and module == "surface_entry.lsrk":
                module = "surface.lsrk"
            if module != "shared.lsrk" and Path(module).stem not in shared:
                raise SystemExit(f"unknown import {module} in {path}")
            imports.setdefault(module, set()).update(n.strip() for n in names.split(","))
        bodies.append("// "+str(path)+"\n"+"".join(body))
    source = "\n\n".join([*parts.values(), *bodies])+"\n"
    types = re.findall(r"^pub record (\w+):", Path("shared.lsrk").read_text(), re.M)
    code = re.sub(r'//[^\n]*|"(?:[^"\\]|\\.)*"', "", source)
    imports["shared.lsrk"].update(set(types) & set(re.findall(r"\b\w+\b", code)))
    # Keep all published K in the graph. Unconsumed helpers share a
    # sibling with the native error functions, away from the Wasm ABI.
    with (S/"native_result.lsrk").open("a") as sibling:
        for name in shared:
            if name+".lsrk" not in imports:
                sibling.write("\n// shared/"+name+".lsrk\n"+(S/(name+".lsrk")).read_text())
    source = "".join(f'from "{module}" import {", ".join(sorted(names))}\n'
                     for module, names in sorted(imports.items())) + source
    (S/"vulkan.lsrk").write_text(source)
    print(f"Joining {len(files)} sources from {len(order)} group manifests and "
          f"{len(shared)} shared modules with shared.lsrk", flush=True)
    native = compile_target("native64", S/"libvulkan.a", b"!<arch>\n",
                            ["--emit-abi", S/"abi", "--static-lib"], "joined")
    wasm = compile_target("wasm32", S/"vulkan.wasm", b"\0asm\1\0\0\0", ["-o"], "joined-wasm")
    return dict(wasm_lean=wasm, shared=shared, order=order, sources=list(map(str, files)),
                providers=list(parts), approved=native[0], sites=native[1],
                sha256=seams.sha(S/"vulkan.lsrk"), providers_sha256={n: seams.sha(S/n) for n in imports},
                schema_sha256=seams.sha(S/"shared.lsrk"))


def verify_join(rows, joined):
    # Check the input used by both compiler invocations independently of
    # the manifests. Private worker units can be absent without changing
    # the portable ABI, so a successful link alone cannot detect the loss.
    root_file = S/"vulkan.lsrk"
    if seams.sha(root_file) != joined["sha256"]:
        raise SystemExit("fleet build source digest mismatch")
    source = root_file.read_text()
    reported = joined["sources"]
    for row in rows:
        folder = Path(row["group"])
        for directory in (folder, folder/"owner"):
            for path in sorted(directory.glob("*.lsrk")):
                marker = "// "+str(path)+"\n"
                body = "".join(line for line in path.read_text().splitlines(keepends=True)
                               if not IMPORT.fullmatch(line.strip()))
                if (reported.count(str(path)) != 1 or source.count(marker) != 1
                        or marker+body not in source):
                    raise SystemExit(f"fleet build needs exactly one complete copy of {path}")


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
    verify_join(rows, combined)
    builds = result["commands"]
    if len(builds) != 2:
        raise SystemExit("expected exactly two production targets")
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
    # --owner validates its generated Rust binding with rustc. The fleet
    # compiles the session declarations as part of both K target graphs,
    # and only the integration check needs the separate native ABI.
    combined["worker_owner_sha256"] = worker_archive()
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
    expanded={}
    for group, name in (("access", "expanded-vectors"), ("admission", "expanded")):
        vectors=Path(group)/"oracle"/name
        log=run(["node","admission/oracle/joined.cjs",S/"vulkan.wasm",vectors],"joined-"+group)
        expanded[group]=int(log.split()[-1])
        assert expanded[group]==len(vectors.read_bytes().splitlines())>0
    combined["expanded_wasm"]=expanded
    combined.update(wasm_results=actual, wasm_runtime=flow, wasm_requests=requests, schema=schema)
    return combined


def exercise_archive(checks):
    # Link the worker test adapter against the combined archive. A group
    # archive cannot satisfy this test if the joint export was omitted.
    target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
    worker=target/"vulkan_workers"
    core=target/"vulkan_core"
    bridge=S/"libworker_bridge.rlib"
    bindings = S/"worker_bridge.rs"
    bindings.write_text((S/"abi/vulkan.rs").read_text()+
                        '\n#[path="worker/ownerabi/gvcompiler.rs"] pub mod compiler;\n')
    run(["rustc","--edition=2024","--crate-type=rlib","--crate-name","worker_bridge",
         bindings,"-L",f"native={S}","-L",f"native={S}/worker","-lstatic=vulkan","-lstatic=gvcompiler","-o",bridge],"archive-bridge")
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
    # Install all five worker adapters only in that copy.
    triple=data["target"]
    tree=core/"overlay"
    source=tree/"gpu/vulkan/src"
    for name in ("thread_join","kept","ffi/pipelines","resources/warm"):
        shutil.copyfile(f"workers/oracle/adapter/{Path(name).name}.rs",source/(name+".rs"))
    original=(Path(os.environ["RUST_TREE"])/"gpu/vulkan/src/cache.rs").read_text()
    report=original[original.index("#[derive(Clone, Debug"):original.index("impl PipelineCacheReport")]
    tests=original[original.index("#[cfg(test)]\n#[path"):]
    (source/"cache.rs").write_text(Path("workers/oracle/adapter/cache.in").read_text()+"\n"+report+tests)
    meta=S/"libworker_bridge.rmeta"
    run(["rustc","--target",triple,"--edition=2024","--crate-type=rlib","--crate-name","worker_bridge",
         "--emit=metadata",bindings,"-o",meta],"archive-android-bridge")
    flags=f"--extern=gv_bridge={core}/libgv_bridge.rmeta --extern=worker_bridge={meta} -Ldependency={core} -Ldependency={S}"
    env={"CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS":flags}
    cargo=["cargo","check","--offline","--locked","--target",triple]
    for workspace,package,options in [
            ("gpu","exact-gpu-vulkan",["--features","frame-pacing,runtime-creation,borrowed-presentation"]),
            ("game","exact-game-android",["--lib"]),
            ("game","exact-game-android-surface-ffi",["--tests"])]:
        run([*cargo,"--manifest-path",tree/workspace/"Cargo.toml","-p",package,*options],
            "archive-"+package,extra=env)
    result["android"]=dict(target=triple,executed=False,adapters=["kept","thread_join","cache","ffi/pipelines","resources/warm"],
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


def replay_logs(group):
    # The portable checks run before some groups' host qualification.
    # Include the extra units only when the writer actually ran them.
    if group not in ("access", "admission", "commands", "windows", "objects", "walk"):
        return {}
    folder = S.parent / ("vulkan_admission_wide" if group == "admission" else "vulkan_"+group)
    paths = {"tests": (folder/"arms.log", folder/"replay.lsrk")}
    if group == "access":
        paths["leases"] = (folder/"lease-tests.log", folder/"leases/test.lsrk")
    if group in ("commands", "windows"):
        paths["extended"] = (folder/"extended/arms.log", folder/"extended/replay.lsrk")
    if group == "objects":
        for filename in Path("objects/join.txt").read_text().splitlines()[1:]:
            name = Path(filename).stem
            paths[name] = (folder/name/"arms.log", folder/name/"replay.lsrk")
    return paths


def completed_replays(group):
    counts = {}
    for key, (report, source) in replay_logs(group).items():
        if not report.is_file() or not source.is_file():
            continue
        result = laser_report.check(json.loads(report.read_text()), source)
        assert result["passed"] == source.read_text().count("pub fn test_") > 0
        counts[key] = result["passed"]
    return counts


def observed_report(group, working):
    # These two checkers compare or preserve their committed Linux
    # evidence and put this host's actual answers in the target tree.
    if group == "walk":
        return S.parent/"vulkan_walk/evidence.json"
    if group == "admission":
        return S.parent/"vulkan_admission_wide/observed.json"
    return working/group/"evidence.json"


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
        for report,source in replay_logs(group).values():
            report.unlink(missing_ok=True)
            source.unlink(missing_ok=True)
        if group in ("walk", "admission"):
            observed_report(group, root).unlink(missing_ok=True)
        (S/"reports"/(group+".json")).unlink(missing_ok=True)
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
                snapshots = str((root/"../../base/snapshot").resolve())
                run(["./check.sh"],group,cwd=working/path,group=group,
                    extra={"BASE_SNAPSHOTS": snapshots, "EXACT3_SNAPSHOTS": snapshots})
                evidence=observed_report(group, working)
            checks[group]=dict(exit=0)
            raw=evidence.read_bytes()
            observed=json.loads(raw)
            assert observed["compiler"]==os.environ["K_PIN"] and observed["exact3"]==os.environ["EXACT3_PIN"]
            checks[group].update(evidence_sha256=hashlib.sha256(raw).hexdigest(),
                                 lean=observed.get("rung1",observed.get("lean")))
            if group == "walk":
                # The first replay duplicates present. Only the second
                # uses the walk group's own model vectors.
                checks[group]["tests"] = observed["model"]["replay"]["tests"]
                assert checks[group]["tests"] == observed["wasm"]["tests"]
                assert completed_replays(group)["tests"] == checks[group]["tests"]
            elif group != "corpus":
                replay = observed["rung2" if group in ("workers", "core") else "replay"]
                checks[group]["tests"] = replay["tests"]
            if group=="access":
                checks[group]["leases"]=observed["leases"]["passed"]
            if group in ("commands", "windows", "objects"):
                replays = completed_replays(group)
                assert set(replays) == set(replay_logs(group))
                assert replays.pop("tests") == checks[group]["tests"]
                checks[group]["additional_tests"] = replays
            if group=="adapter":
                checks[group]["additional"]=adapter_reports(working/path)
            if group=="workers":
                worker=S.parent/"vulkan_workers"
                laser_report.check(json.loads((worker/"test.log").read_text()),worker/"replay.lsrk")
                checks[group]["threads"]=observed["native"]["passed_per_side"]
                checks[group]["session_tests"]={name: observed["rung2"][name]["tests"]
                                                for name in ("meter","handoff","warm_queue")}
                checks[group]["worker_owner_sha256"]=observed["rung1"]["owner_sha256"]
            if row["state"]=="open":
                # Preserve each writer's ledger and evidence. Save our actual run separately.
                copy=S/"reports"/(group+".json")
                copy.parent.mkdir(exist_ok=True)
                copy.write_bytes(raw)
        except (AssertionError,SystemExit,OSError) as err:
            failures.append(f"{group}: {err}")
            checks[group] = dict(error=str(err), exit=err.code if isinstance(err,SystemExit) else 1)
            replays = completed_replays(group)
            for key in ("tests", "leases"):
                if key in replays:
                    checks[group][key] = replays.pop(key)
            if replays:
                checks[group]["additional_tests"] = replays
    combined = combine(rows)
    if not full:
        print(json.dumps(combined_coverage(rows,checks)))
    if any("error" in result and "tests" not in result for result in checks.values()):
        sys.exit("\n".join(failures))
    if full:
        totals = checks["adapter"]["additional"]
        for name, count in {"native":combined["wasm_results"],"runtime":combined["wasm_runtime"],
                            **combined["wasm_requests"]}.items():
            assert count==totals[name]["comparisons"]
        if "workers" in combined["order"]:
            assert combined["worker_owner_sha256"] == checks["workers"]["worker_owner_sha256"]
            combined["archive_tests"]=exercise_archive(checks)
        data = dict(exact3=os.environ["EXACT3_PIN"],compiler=os.environ["K_PIN"],
                    groups=checks,coverage=combined_coverage(rows,checks),joined=combined,commands=commands)
        data["failures"]=failures
        Path("combined-evidence.json").write_text(json.dumps(data,indent=2)+"\n")
        # A driver's late failure must still fail the root check. Run the
        # independent archive checks first, without reusing a stale report.
        for script in (["wasm_replay.py"], ["seams.py"], ["row_arrays.py"],
                       ["targeted.py", "--staged"], ["linked.py"]):
            subprocess.run([sys.executable, "oracle/"+script[0], *script[1:]], check=True)
        if failures:
            sys.exit("\n".join(failures))


if __name__=="__main__":
    main()
