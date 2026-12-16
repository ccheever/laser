"""Compile the landed Metal groups as a single import graph in manifest order."""
from collections import Counter
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import shutil

from schema import generate


def groups():
    table = Path("GROUPS.tsv").read_text().splitlines()
    assert table[0] == "group\tpaths\tneeds\tready\tstate"
    seen = set()
    for row in csv.DictReader(table, delimiter="\t"):
        key = row["group"]
        assert re.fullmatch("[a-z0-9_]+", key) and key not in seen, key
        assert row["ready"] in ("yes", "no") and row["state"] in ("lead", "open", "done")
        assert set(row["needs"].split(",")) - {"-"} <= seen, key
        seen.add(key)
        yield row, Path(key)


def run_groups(work, run):
    # A check can refresh its own evidence. Preserve the group writer's
    # checkout and give the copy the same siblings as the original.
    root = work / "groups"
    if root.exists():
        shutil.rmtree(root)
    shutil.copytree(".", root, ignore=shutil.ignore_patterns(".git", "__pycache__", "target"))
    result = {}
    failures = {}
    incomplete = work/"failed-groups.json"
    incomplete.unlink(missing_ok=True)
    for row, folder in groups():
        key = folder.name
        if key == "reports":
            continue  # The root driver owns these checks.
        if not (folder / "check.sh").is_file():
            if (folder / "join.txt").exists() or row["state"] == "done":
                raise RuntimeError(f"{key}: landed group missing check.sh")
            continue
        target = work / ("group_" + key)
        target.mkdir(exist_ok=True)
        env = dict(os.environ, CARGO_TARGET_DIR=str(target), TMPDIR=str(target))
        env.pop("GM_WORK", None)
        print(f"Checking Metal group {key}", flush=True)
        dest = root / key
        # Resources publishes into its Cargo scratch directory. Do not let
        # either a previous run or a tracked report stand in for that output.
        evidence = dest / "evidence.json"
        if key == "resources":
            env["GM_BASE_SNAPSHOTS"] = str(Path("../../base/snapshot").resolve())
            resource_report = target / "metal_resources/evidence.json"
            resource_report.unlink(missing_ok=True)
            evidence.unlink(missing_ok=True)
        try:
            run(["bash", "./check.sh"], key+"-check.log", cwd=dest, env=env)
        except SystemExit as error:
            # The subprocess runner has saved the failure. Continue checking
            # independent groups and never read the failed group's old evidence.
            failures[key] = str(error)
            print(f"{key} failed, see {key}-check.log", flush=True)
            continue
        if key == "resources":
            if not resource_report.is_file():
                failures[key] = "missing fresh metal_resources/evidence.json"
                continue
            shutil.copyfile(resource_report, evidence)
        entry = {"exit":0}
        if key=="native" or (folder/"oracle/spec.py").exists():
            native = json.loads((dest/"evidence.json").read_text())
            assert native["compiler"]==env["K_PIN"] and native["exact3"]==env["EXACT3_PIN"]
            entry.update(rung1=native["rung1"], rung2=native["rung2"])
            result2 = native["rung2"]
            print(f"{key} passed {result2['passed']} tests on {len(result2['arms'])} builds "
                  f"against {sum(result2['vectors'].values())} observations", flush=True)
        if evidence.is_file():
            entry["evidence_sha256"] = hashlib.sha256(evidence.read_bytes()).hexdigest()
            published = folder / "evidence.json"
            if published.is_file():
                entry["published_evidence_sha256"] = hashlib.sha256(published.read_bytes()).hexdigest()
        result[key] = entry
    if failures:
        # Preserve the ordinary nonzero status and the previous successful
        # evidence. Still exercise the real joined graph on this exact tree.
        diagnostic = dict(failures=failures, passed=result)
        incomplete.write_text(json.dumps(diagnostic, indent=2)+"\n")
        diagnostic["joined"] = joined(work, run, True)
        incomplete.write_text(json.dumps(diagnostic, indent=2)+"\n")
        raise SystemExit("Metal group checks failed: "+", ".join(failures))
    return result


def three_arm(laser, path, run, name):
    result = json.loads(run([laser, "test", path, "--json"], name+".log"))
    from test_report import completed
    completed(result, path)
    return dict(tests=result["passed"], arms=result["arms"])


def required_exports(bindings):
    # Check the actual linked archive too. A generated declaration alone
    # cannot detect a stale cached object that lacks the exported entry.
    required = set()
    for path in bindings.glob("*.rs"):
        required.update(re.findall(r"\bpub fn (laser_\w+)\(", path.read_text()))
    return required


def check_exports(required, names, artifact):
    definitions = Counter(names)
    invalid = sorted(k for k in required if definitions[k]!=1)
    if not required or invalid:
        raise RuntimeError(f"Missing or duplicate {artifact} definitions: {invalid}")
    return len(required)


def joined(work, run, test):
    laser = os.environ["LASER"]
    path = work / "graph"
    if path.exists():
        shutil.rmtree(path)
    path.mkdir()
    info = generate(path)
    run([laser, "check", path/"shared.lsrk"], "shared.log")
    if test:
        info.update(three_arm(laser, path/"schema_test.lsrk", run, "schema"))
        assert info["tests"] == info["records"]
    run([laser, "build", path/"schema_test.lsrk", "--release", "--lean",
         "--static-lib", path/"libschema.a"], "schema-lean.log")
    shutil.copyfile("vendor/base/007/libm/integral.lsrk", path/"integral.lsrk")
    import archive_digest
    archive_digest.stage(".",path)
    expected, imports, calls, order = [], [], [], []
    for source in sorted(Path("shared").glob("gm_*.lsrk")):
        shutil.copyfile(source, path/source.name)
        expected.append(source.stem)
    for source in Path("vendor/device/shared").glob("*.lsrk"):
        shutil.copyfile(source, path/source.name)
    for source in ("rows.lsrk","arena_ops.lsrk"):
        shutil.copyfile(Path("shared",source),path/source)
    shutil.copyfile("shared/entry.lsrk", path/"gm_shared_link.lsrk")
    imports.append('from "gm_shared_link.lsrk" import gm_shared_link')
    calls.append("\tif not gm_shared_link(): return false")
    for row, folder in groups():
        manifest = folder / "join.txt"
        if not manifest.exists():
            if any(folder.glob("*.lsrk")) or row["state"] == "done":
                raise RuntimeError(f"{folder}: missing production join.txt")
            continue
        order.append(folder.name)
        for file in manifest.read_text().splitlines():
            if not file.strip() or file.startswith("#"):
                continue
            source = folder / file
            assert source.resolve().is_relative_to(folder.resolve()) and source.suffix == ".lsrk", source
            dest = path / source.name
            assert not dest.exists(), f"{source} duplicates a staged module"
            shutil.copyfile(source, dest)
            expected.append(source.stem)
        hook = folder / "link.lsrk"
        if not hook.is_file():
            hook = Path("oracle", "links", folder.name+".lsrk")
        module = "gm_link_" + folder.name
        shutil.copyfile(hook, path / (module+".lsrk"))
        fn = f"gm_{folder.name}_link"
        imports.append(f'from "{module}.lsrk" import {fn}')
        calls.append(f"\tif not {fn}(): return false")
    entry = path / "metal_joined.lsrk"
    entry.write_text("\n".join(imports + ["", "pub fn test_gm_landed() -> bool:",
                      "\tfacets fuel"] + calls + ["\treturn true", ""]))
    target = path / "abi"
    # Build into the freshly staged graph. Previous successful outputs in
    # the shared target directory cannot satisfy this invocation.
    archive = path / "libgm_joined.a"
    wasm = path / "metal_joined.wasm"
    output = run([laser, "build", entry, "--release", "--lean", "--emit-abi", target,
                  "--static-lib", archive], "joined-lean.log")
    approved, total = map(int, re.search(r"LEAN (\d+)/(\d+)", output).groups())
    missing = [m for m in expected if not (target/(m+".rs")).is_file()]
    if missing:
        raise RuntimeError("Unreachable production modules: "+", ".join(missing))
    if not archive.is_file():
        raise RuntimeError("Joined native build produced no archive")
    symbols = run(["nm", "-g", archive], "joined-nm.log")
    required = required_exports(target)
    exports = check_exports(required, re.findall(r"\bT _?(laser_\w+)\b", symbols), "archive")
    result = dict(order=order, modules=expected, exports=exports, approved=approved, residual=total-approved, schema=info)
    built = run([laser, "build", entry, "--target=wasm32", "--release", "--lean", "-o", wasm],
                "joined-wasm-build.log")
    good, sites = map(int, re.search(r"LEAN (\d+)/(\d+)", built).groups())
    if not wasm.is_file():
        raise RuntimeError("Joined wasm32 build produced no module")
    functions = json.loads(run(["node", "oracle/wasm_exports.mjs", wasm], "joined-wasm-exports.log"))
    wasm_exports = check_exports(required, functions, "wasm32")
    result["wasm32"] = dict(approved=good, residual=sites-good, size=wasm.stat().st_size, exports=wasm_exports)
    archive.replace(work / archive.name)
    wasm = wasm.replace(work / wasm.name)
    # Use only bindings emitted by this graph for the native overlay.
    if (work/"abi").exists():
        shutil.rmtree(work/"abi")
    shutil.copytree(target, work/"abi")
    if test:
        import importlib.util
        spec = importlib.util.spec_from_file_location("metal_shared_tests", "shared/suite.py")
        suite = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(suite)
        result["shared"] = suite.verify(path,run)
        from blits import verify_sweep
        result["shared"]["copy_sweep_refused"] = verify_sweep()
        from presentations import verify
        result["history"] = verify(work, run)
        result["wasm32"].update(json.loads(run(["node", "oracle/portable.mjs", wasm], "joined-wasm.log")))
        result["wasm32"]["counter_requests"] = json.loads(
            run(["node", "oracle/requests.mjs", wasm], "requests-wasm.log"))
        result.update(three_arm(laser, entry, run, "joined-test"))
        assert result["tests"] > 0
    print(f"Joined {len(expected)} modules from {order} with {info['records']} shared records, "
          f"{exports} ABI exports on both targets, Lean native {approved}/{total}, wasm32 {good}/{sites}", flush=True)
    return result
