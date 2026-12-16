"""Build the native graph and run landed checkers in the published writer order."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

import records
from inventory import audit, coverage_path
import shared_checks
import batch_probe
import entry_probe
import world_lock_probe
import published
from projections import declarations, selected

ROOT = Path.cwd()
WORK = Path(os.environ["AT_WORK"]).resolve()
LASER = os.environ["LASER"]
IMPORT = re.compile(r'^from "([^"]+)" import (.*)$')


def manifest():
    return list(csv.DictReader(Path("GROUPS.tsv").read_text().splitlines(), delimiter="\t"))


def sources(group):
    folder = ROOT / group
    order = folder / "order"
    if order.exists():
        for row in order.read_text().splitlines():
            name = row.split("#", 1)[0].strip()
            if name:
                path = (folder / name).resolve()
                if group == "diagnostics" and path.parent == folder/"vendor/op":
                    path = ROOT/"vendor/cli/op"/path.name
                if not path.is_relative_to(ROOT) or path.suffix != ".lsrk":
                    raise ValueError(f"bad production path {group}/{name}")
                yield path
    else:
        yield from sorted(folder.glob("*.lsrk"))
    if group=="navigation" and (ROOT/"lead_navigation/order").exists():
        yield from sources("lead_navigation")


def approvals(log):
    match = re.search(r"(?:LEAN (\d+)/(\d+)|(\d+)/(\d+) CheckIr sites approved by Lean)", log)
    if not match:
        raise ValueError("missing Lean approval counts")
    return tuple(int(n) for n in match.groups() if n is not None)


def graph(groups):
    """Flatten private dependencies once. Keep the public layout as a sibling."""
    frozen = ROOT / "types.lsrk"
    labels = set(re.findall(r"^pub record (\w+):", frozen.read_text(), re.M))
    # A shared provider may have disjoint projections in two consumers.
    # Resolve their union before first use, retaining provider order.
    inputs = [(path, group) for group in groups for path in sources(group)]
    # Include published interfaces before any writer has adopted them.
    # Already imported bodies are deduplicated below.
    if "catalogue" in groups:
        inputs += [(p,"shared") for p in sorted((ROOT/"shared").glob("*.lsrk"))
                   if not p.name.endswith("_tests.lsrk")]
    clip=ROOT/"capture/vendor/site.lsrk"
    types=ROOT/"vendor/engine/core_plan/types.lsrk"
    all_paths={path for path,_ in inputs}
    if clip in all_paths and types in all_paths:
        if selected(types.read_text(),"CpClipboardSite").strip()!=clip.read_text().strip():
            raise ValueError("capture and core plan disagree on CpClipboardSite")
        inputs=[item for item in inputs if item[0]!=clip]
    projections = {}
    for path, _ in inputs:
        data = path.read_bytes()
        key = hashlib.sha256(data).digest()
        text = data.decode()
        requested = declarations(path, text)
        if path==types and clip in all_paths:
            requested+=selected(text,"CpClipboardSite")
        if path.parent==ROOT/"lead_navigation":
            # The independent recorders use three names for different ABIs.
            requested=re.sub(r"\bat_navigation_(extract|near|capture)\b",r"at_lead_navigation_\1",requested)
        first = projections.setdefault(key, requested)
        if first == requested or first == text:
            continue
        if requested == text:
            projections[key] = text
            continue
        def names(body):
            return re.findall(r"^(?:pub )?(?:record|const|fn) (\w+)\b", body, re.M)
        required = set()
        for body in (first, requested):
            decls = names(body)
            if selected(text, " ".join(decls)) != body:
                raise ValueError(f"not a declaration projection: {path}")
            required.update(decls)
        projections[key] = selected(text, " ".join(k for k in names(text) if k in required))
    # Core Plan bundles the decimal parser inside native0. Canvas
    # vendors the same declarations in two standalone number modules.
    # Only share declarations that both consumers actually selected.
    # A different implementation must fail the join, never win by order.
    native = ROOT / "vendor/engine/core_plan/native/vendor"
    canvas = ROOT / "canvas/vendor/num"
    supplied = {path for path, _ in inputs}
    for part, provider in [(canvas/"decimal.lsrk", native/"native0.lsrk"),
                           (canvas/"records.lsrk", native/"num/records.lsrk")]:
        if part not in supplied or provider not in supplied:
            continue
        key = hashlib.sha256(part.read_bytes()).digest()
        original = hashlib.sha256(provider.read_bytes()).digest()
        if key == original:
            continue
        pattern = r"^(?:pub )?(?:record|const|fn) (\w+)\b"
        names_here = re.findall(pattern, projections[key], re.M)
        names_there = set(re.findall(pattern, projections[original], re.M))
        common = [k for k in names_here if k in names_there]
        if not common:
            continue
        shared = " ".join(common)
        if selected(projections[key], shared) != selected(projections[original], shared):
            raise ValueError(f"conflicting number declarations in {part} and {provider}")
        remaining = " ".join(k for k in names_here if k not in names_there)
        projections[key] = selected(projections[key], remaining)
    used, seen, pieces, paths = set(), set(), [], []
    def add(path, group):
        data = path.read_bytes()
        digest = hashlib.sha256(data).digest()
        if digest in seen:
            return
        seen.add(digest)
        if data == frozen.read_bytes():
            return
        body = []
        projection = projections.get(digest)
        if projection is None:
            projection = declarations(path, data.decode())
        for line in projection.splitlines():
            match = IMPORT.fullmatch(line)
            if not match:
                body.append(line)
                continue
            name, imports = match.groups()
            names = {v.strip() for v in imports.split(",")}
            if Path(name).name == "types.lsrk" and names <= labels:
                used.update(names)
                continue
            candidates = [path.parent / name, ROOT / group / name,
                          ROOT / group / "vendor/base" / name, ROOT / "vendor/base" / name,
                          ROOT / name]
            if path.parent in (ROOT/"shared", ROOT/"vendor/toml"):
                # Reuse the world's unmodified reader and renderer.
                candidates.extend([ROOT/"vendor/toml"/name, ROOT/"world/vendor/toml"/name])
            dep = next((p.resolve() for p in candidates if p.is_file()), None)
            if not dep or not dep.is_relative_to(ROOT):
                raise ValueError(f"{path.relative_to(ROOT)} cannot resolve {name}")
            add(dep, group)
        paths.append(str(path.relative_to(ROOT)))
        # The compiler chooses one indentation convention per file.
        # Convert only complete indentation levels in the scratch unit.
        pieces.append(re.sub(r"^(?:  )+", lambda m: "\t"*(len(m[0])//2),
                             "\n".join(body), flags=re.M))
    for path, group in inputs:
        add(path, group)
    joined = "\n\n".join(pieces) + "\n"
    # Some consumers normally join the shared type definitions in scratch.
    code = re.sub(r'//[^\n]*|b"(?:\\.|[^"\\])*"', "", joined)
    used.update(labels.intersection(re.findall(r"\bAt\w+", code)))
    head = 'from "types.lsrk" import ' + ", ".join(sorted(used)) + "\n" if used else ""
    return head + joined, paths


def build(groups):
    folder = WORK / "joined"
    folder.mkdir(exist_ok=True)
    shutil.copyfile("types.lsrk", folder / "types.lsrk")
    source, paths = graph(groups)
    (folder / "apple_join.lsrk").write_text(source)
    cmd = [LASER, "build", "apple_join.lsrk", "--release", "--lean", "--static-lib", "libat.a", "--emit-abi", "abi"]
    run = subprocess.run(cmd, cwd=folder, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    (folder / "lean.log").write_text(run.stdout)
    if run.returncode:
        raise RuntimeError(run.stdout[:1800])
    ok, total = approvals(run.stdout)
    print(f"Joined {len(paths)} source files from {groups}, Lean {ok}/{total}", flush=True)
    return dict(groups=groups, order=paths, command="laser " + " ".join(cmd[1:]),
                sha256=hashlib.sha256(source.encode()).hexdigest(), approved=ok, residual=total-ok)


def wasm_build(*, run_smoke=True):
    folder = WORK / "joined"
    text = (folder / "apple_join.lsrk").read_text()
    # Flattening module boundaries would accidentally export the internal
    # arena loans to the Wasm host. Preserve every body, changing visibility
    # for those K-only calls in the scratch entry module.
    text = re.sub(r"^pub fn (at_[a-z0-9_]+\([^\n]*Arena\[.*)$",
                  r"fn \1",text,flags=re.M)
    (folder / "apple_join_wasm.lsrk").write_text(text)
    cmd = [LASER,"build","apple_join_wasm.lsrk","--release","--lean",
           "--target=wasm32","-o","joined.wasm"]
    p = subprocess.run(cmd,cwd=folder,capture_output=True,text=True)
    log = p.stdout + p.stderr
    (folder / "wasm.log").write_text(log)
    if p.returncode:
        raise RuntimeError(log[:1600])
    a,n = approvals(log)
    if not run_smoke:
        print(f"Joined Wasm Lean {a}/{n}",flush=True)
        return dict(command="laser " + " ".join(cmd[1:]), approved=a, residual=n-a,
                    sha256=hashlib.sha256(text.encode()).hexdigest())
    smoke = subprocess.check_output(["node",ROOT/"oracle/joined_wasm.js","joined.wasm"],
                                    cwd=folder,text=True)
    print(f"Joined Wasm Lean {a}/{n} {smoke.strip()}",flush=True)
    return dict(command="laser " + " ".join(cmd[1:]), approved=a, residual=n-a,
                sha256=hashlib.sha256(text.encode()).hexdigest(), **json.loads(smoke))


def integration_failures(record):
    # Diagnostics records the stock and linked failures separately.
    # Keep the exact commands and test counts, without host-local paths
    # or multi-page captured output from the copied workspace.
    # The haptics writer uses a flat checks list. Include only actual
    # suites. The negative controls are supposed to exit nonzero.
    if isinstance(record.get("checks"),list):
        failures=[]
        for check in record["checks"]:
            if not isinstance(check,dict) or not check.get("exit") or not check.get("failed"):
                continue
            case={k:check[k] for k in ("step","command","exit","passed","failed","ignored",
                                       "filtered","failures","reference") if k in check}
            diagnostic=re.search(r"Swift has [0-9]+ lines, ceiling [0-9]+",check.get("output",""))
            if diagnostic:
                case["refusal"]=diagnostic[0]
            failures.append(case)
        if failures:
            return failures
    probe = record.get("rung3", {})
    if not isinstance(probe, dict):
        return []
    tests = probe.get("tests", [])
    if not isinstance(tests, list):
        return []
    fields = ("command", "status", "suites", "passed", "failed", "ignored",
              "filtered", "failures", "refusal")
    failed = []
    for case in [probe.get("reference_control"), *tests]:
        if isinstance(case, dict) and case.get("status"):
            failed.append({key: case[key] for key in fields if key in case})
    return failed


def run_group(group, arguments, details=None):
    if group == "controls":
        # The group owns its coverage and evidence. Keep the
        # original hook driver as a separate check of the lead adapter.
        local_args = [] if arguments == ["integrate"] else arguments
        local = run_copy(group, local_args, details)
        if arguments == ["bench"]:
            return local
        original = subprocess.call([sys.executable, "-B", "oracle/check.py", *arguments])
        if details is not None:
            details.update(hook_exit=original, hook_args=arguments, controls_exit=local)
        return local or original
    if group == "catalogue":
        return subprocess.call(["./check.sh", *arguments], cwd=ROOT / group)
    return run_copy(group, arguments, details)


def group_target(group, env):
    target = (WORK / "groups" / group).resolve()
    # Ordering passes its Cargo directory as TMPDIR to exact-macos. Leave
    # space for the temporary fixture and /runtime/link in sockaddr_un.
    if group == "ordering" and sys.platform == "darwin" and len(os.fsencode(target)) > 76:
        short = env.get("AT_TEST_TMPDIR")
        if not short and env.get("LANE_ROOT"):
            short = Path(env["LANE_ROOT"]) / "scratch"
        if short:
            key = hashlib.sha256(os.fsencode(target)).hexdigest()[:10]
            candidate = Path(short).resolve() / ("ord-" + key)
            if len(os.fsencode(candidate)) < len(os.fsencode(target)):
                return candidate
    return target


def reference_peers(clone, group, snapshots):
    # Group scripts compare vendored sources against independently
    # published originals. The scratch tree has no siblings by default.
    exact3 = clone.parents[1]
    (exact3/"base").mkdir()
    (exact3/"base/snapshot").symlink_to(snapshots.resolve(), target_is_directory=True)
    if group == "diagnostics":
        for vendor, ref in [("op", "cli/op"), ("diag", "diag")]:
            folder = exact3 / ref
            folder.mkdir(parents=True)
            for file in (clone/group/"vendor"/vendor).glob("*.lsrk"):
                shutil.copyfile(snapshots.resolve().parents[1]/ref/file.name, folder/file.name)
                if vendor == "op":
                    # Match the independently vendored provider selected
                    # by sources(). Leave the group's checkout untouched.
                    shutil.copyfile(clone/"vendor/cli/op"/file.name, file)


def run_copy(group, arguments, details=None):
    # A group's own script can refresh that group's evidence. Never write
    # its checkout from the lead lane. Copy the shared files with it.
    with tempfile.TemporaryDirectory(prefix=group+"-", dir=WORK) as scratch:
        clone = Path(scratch) / "apple/tool"
        shutil.copytree(ROOT, clone, symlinks=True, ignore=shutil.ignore_patterns(".git", "__pycache__"))
        if group == "symbols" and not arguments:
            import symbol_receipts
            refreshed = symbol_receipts.stage(clone)
            if details is not None and refreshed:
                details["refreshed_receipts"] = refreshed
        import limits
        if group == "seeds" and not arguments:
            limits.seed_workspace(clone)
        skipped = limits.process_boundary(clone, group)
        if skipped and details is not None:
            details["excluded_process_test"] = skipped
        limited = limits.bound(clone, group)
        if details is not None and limited:
            details["mutation_schedule"] = limited
        # Some group checks open the original sibling path directly.
        # Recreate that layout in the isolated tree for read-only comparisons.
        snapshots = Path(os.environ.get("AT_BASE_SNAPSHOTS", ROOT.parents[1] / "base/snapshot"))
        reference_peers(clone, group, snapshots)
        env = os.environ.copy()
        if group == "selection":
            # The original selection suite uses the controls Cargo overlay.
            env["AT_WORK"] = str(WORK)
        else:
            env.pop("AT_WORK", None)
        # Pass AT_SDKROOT to the group. Only its native Laser calls
        # need the older linker stubs. AppKit tests use active Xcode.
        # Swift identifies a module by its cache path. Reusing the
        # same Cargo target through a symlink can expose one PCM as
        # two modules unless Cargo and the overlay agree on the path.
        target = group_target(group, env)
        env.update(CARGO_TARGET_DIR=str(target), TMPDIR=scratch)
        Path(env["CARGO_TARGET_DIR"]).mkdir(parents=True, exist_ok=True)
        evidence = clone / group / "evidence.json"
        previous = evidence.stat().st_mtime_ns if evidence.is_file() else None
        # haptics/check.sh sources the lane environment again and loses
        # the per-copy target. Cargo can then reuse an embedded manifest
        # path from diagnostics. Run the identical Python entry point
        # with this already-sourced environment and isolated Cargo root.
        command = ([sys.executable,"-B","oracle/check.py"] if group=="haptics"
                   else ["bash","check.sh"])
        # Preserve the package checker's own exit. When its cached
        # view detaches, diagnose the same fresh binary independently.
        package_wasm = target / "packages/packages.wasm"
        prior = package_wasm.stat().st_mtime_ns if package_wasm.is_file() else None
        status = subprocess.call([*command, *arguments], cwd=clone / group, env=env)
        if (group == "packages" and status and details is not None and package_wasm.is_file()
                and package_wasm.stat().st_mtime_ns != prior):
            vectors = clone / group / "oracle/vectors.tsv"
            expected = len(vectors.read_bytes().splitlines()) + 2
            retry = subprocess.run(["node", ROOT/"oracle/wasm.js", package_wasm, str(expected)],
                                   env=env, text=True, capture_output=True)
            details["fresh_view_replay"] = dict(
                command=f"node oracle/wasm.js packages.wasm {expected}",
                sha256=hashlib.sha256(package_wasm.read_bytes()).hexdigest(),
                exit=retry.returncode, output=(retry.stdout+retry.stderr)[:1000])
            print("Independent package replay", details["fresh_view_replay"], flush=True)
        if group == "controls" and details is not None and evidence.is_file() and evidence.stat().st_mtime_ns != previous:
            details["evidence"] = json.loads(evidence.read_text())
        if status and details is not None and evidence.is_file() and evidence.stat().st_mtime_ns != previous:
            try:
                failures = integration_failures(json.loads(evidence.read_text()))
            except (ValueError, AttributeError) as err:
                print(f"Could not read {group} failure evidence: {err}", flush=True)
            else:
                if failures:
                    details["integration_failures"] = failures
        return status


def aggregate(rows):
    reference = Path(os.environ["RUST_TREE"])
    audit()
    headers = coverage_path("controls").read_text().splitlines()[0].split(",")
    combined = []
    for item in rows:
        group = item["group"]
        path = coverage_path(group)
        local = {}
        if path.is_file():
            for row in csv.DictReader(path.read_text().splitlines()):
                # Controls retained the crate-relative names from the
                # original manifest. Other groups use group-relative paths.
                base = ROOT if group == "controls" else ROOT / group
                names = []
                for part in row["k_paths"].split():
                    source = (base / part).resolve()
                    if not source.is_file():
                        raise ValueError(f"missing {group} coverage source {part}")
                    names.append(source.relative_to(ROOT).as_posix())
                row["k_paths"] = " ".join(names)
                local[row["rust_path"]] = row
        if group=="navigation" and (ROOT/"lead_navigation/inputs.csv").exists():
            # Two independently recorded suites, one manifest row per path.
            # Retain the strongest result without modifying the group table.
            for alt in csv.DictReader((ROOT/"lead_navigation/inputs.csv").read_text().splitlines()):
                old=local[alt["rust_path"]]
                if int(old["rung"])>=int(alt["rung"]):continue
                if old["rust_lines"]!=alt["rust_lines"]:raise ValueError(alt["rust_path"])
                names=[]
                for name in alt["k_paths"].split():
                    source=(ROOT/"lead_navigation"/name).resolve(strict=True)
                    names.append(str(source.relative_to(ROOT)))
                alt.update(k_paths=" ".join(names),notes="Lead recorder. "+alt["notes"])
                local[alt["rust_path"]]=alt
        for rust in item["paths"].split(","):
            if rust in local:
                combined.append(local[rust])
                continue
            name = Path(rust).name
            kind = "test" if "/tests/" in rust or name.endswith("_tests.rs") else "src"
            if name == "build.rs":
                kind = "build"
            count = len((reference / rust).read_bytes().splitlines())
            combined.append(dict(zip(headers, [rust, count, kind, "untouched", 0, "", group+" pending"])))
    with open("aggregate.csv", "w", newline="") as output:
        writer = csv.DictWriter(output, headers, lineterminator="\n")
        writer.writeheader()
        writer.writerows(sorted(combined, key=lambda r:r["rust_path"]))


def catalogue_tests(manifest_path=None):
    """Replay the original file cases serially in two private Rust workspaces."""
    import compiler_guard
    pin = compiler_guard.identity()
    # Rebuild the linked graph first. A receipt with a different input order
    # cannot be used to replay a newly integrated group.
    if sys.platform != "darwin":
        reason = "catalogue-tests requires the Apple SDK and Darwin resident build"
        print("Not run", reason, flush=True)
        return {"not_run": reason}
    if manifest_path is None:
        subprocess.run([sys.executable, "-B", "oracle/combined.py", "targets"], check=True)
        manifest_path = WORK / "joined-targets.json"
    compiler_guard.verify(pin)
    reports = WORK / "catalogue-files"
    reports.mkdir(exist_ok=True)
    program = Path("catalogue/oracle/file_replay.py")
    for mode in ("stock", "linked"):
        folder = reports / (mode + "-run")
        folder.mkdir(exist_ok=True)
        env = dict(os.environ, AT_WORK=str(folder), AT_CATALOGUE_RESULTS=str(reports),
                   TMPDIR=str(folder), CARGO_TARGET_DIR=str(folder/"cargo"))
        phases = ["initial", "publications", "helper"]
        if mode == "linked":
            phases.insert(1,"seed")
            phases.append("compare")
        for phase in phases:
            compiler_guard.verify(pin)
            subprocess.run([sys.executable, "-B", program, mode, WORK/"joined", phase, manifest_path],
                           env=env, check=True)
    compiler_guard.verify(pin)
    receipt = json.loads((reports/"catalogue-cases.json").read_text())
    assert receipt["linked"]["graph"] == json.loads(manifest_path.read_text())["joined"]["sha256"]
    print("Catalogue case evidence", reports/"catalogue-cases.json", flush=True)
    return receipt


def main():
    mode = sys.argv[1:]
    snapshots = published.verify(ROOT)
    if mode == ["catalogue-tests"]:
        return catalogue_tests()
    if mode == ["audit"]:
        raise SystemExit(subprocess.call([sys.executable,"-B","catalogue/oracle/audit_check.py",WORK/"joined-targets.json"]))
    if mode == ["bench"]:
        raise SystemExit(run_group("controls", mode))
    if mode not in ([], ["build"], ["joined"], ["integrate"], ["targets"]):
        raise SystemExit("usage: ./check.sh [targets|build|joined|bench|integrate|audit|catalogue-tests]")
    rows = manifest()
    groups = [row["group"] for row in rows if list(sources(row["group"]))]
    # A coordinated compiler update can replace the executable while
    # a mutation sweep is still running. Do not accept a mixed run.
    compiler = hashlib.sha256(Path(LASER).read_bytes()).hexdigest()
    checker = Path(os.environ["LASER_LEAN_CHECK"])
    proof_hash = hashlib.sha256(checker.read_bytes()).hexdigest()
    results = {"compiler_sha256": compiler, "checker_sha256": proof_hash,
               "base": snapshots, "compiler_pin": os.environ["K_PIN"],
               "exact3_pin": os.environ["EXACT3_PIN"]}
    failures = []
    try:
        if mode != ["build"]:
            results["records"] = records.verify(WORK / "records")
            print("Cross-module record checks", results["records"], flush=True)
            previous = os.environ.get("AT_PREVIOUS_TARGETS", "") if mode == ["targets"] else None
            results["shared_interfaces"] = shared_checks.all_checks(previous)
            import seam_sweep
            results["shared_mutations"] = {name:seam_sweep.check(name,verify_only=True)
                for name in ("linkjob","compiled","providerloan","hostchild","pages","treejob","bootstraploan","stampjob","setowner")}
            results["recipe_vectors"] = batch_probe.verify()
            results["entry_vectors"] = entry_probe.verify(compare=mode not in (["build"], ["targets"]))
            results["world_lock_vectors"] = world_lock_probe.verify(compare=mode not in (["build"], ["targets"]))
        results["joined"] = build(groups)
        results["joined_wasm"] = wasm_build(run_smoke=mode!=["build"])
    except Exception as err:
        print("Joined graph:", err, file=sys.stderr, flush=True)
        failures.append("joined")
    checks = {}
    for row in ([] if mode in (["targets"],["build"]) else rows):
        group = row["group"]
        launcher = Path(group) / "check.sh"
        if not launcher.exists():
            if group in groups:
                print("Missing checker for", group, flush=True)
                failures.append(group)
            continue
        if mode == ["joined"]:
            # Repeat every landed writer's check on a merge. The lead's
            # mutation sweeps run in the full check separately.
            args = ["build"] if group in ("controls", "selection", "catalogue") else []
        elif group == "selection":
            # This includes all regular replays, generated comparisons,
            # bounded samples and integration. The additional exhaustive
            # matrix in the selection runner is for the freeze.
            args = ["verify"]
        else:
            args = mode if group == "controls" else []
        print("Checking", group, flush=True)
        details = {}
        try:
            status = run_group(group, args, details)
        except OSError as err:
            print(f"Checking {group} failed to start: {err}", file=sys.stderr, flush=True)
            status = 1
        checks[group] = {"command": " ".join(
            (["cd haptics && python3 -B oracle/check.py"] if group=="haptics" else [group+"/check.sh"]) +
            ([] if group=="controls" and args==["integrate"] else args)),
            "exit": status, **details}
        if status:
            failures.append(group)
    if mode not in (["build"], ["targets"]) and "selection" in groups and "joined" not in failures:
        import linked
        try:
            results["linked"] = linked.check()
            results["selection_probe"] = json.loads((WORK / "joined/field-probe.json").read_text())
            if any(s["exit"] or not s["passed"] for s in results["linked"]):
                failures.append("linked")
        except Exception as err:
            print(f"Joined adapters failed: {err}", file=sys.stderr, flush=True)
            failures.append("linked")
    if mode in ([],["joined"],["integrate"]) and "joined" not in failures and "catalogue" in groups:
        manifest_path=WORK/"audit-inputs.json"
        # Only a successful library build can reach this point. Retain
        # independent group failures in the parent run and its audit input.
        manifest_path.write_text(json.dumps(dict(**results,group_failures=failures,failures=[f for f in failures if f=="joined"])))
        status=subprocess.call([sys.executable,"-B","catalogue/oracle/audit_check.py",manifest_path])
        if status:
            failures.append("catalogue audit")
        else:
            results["audit"]=json.loads((WORK/"joined/audit-check.json").read_text())
        if mode == []:
            try:
                results["catalogue_files"] = catalogue_tests(manifest_path)
            except Exception as err:
                print("Catalogue file replay failed", err, file=sys.stderr, flush=True)
                failures.append("catalogue file replay")
    if compiler != hashlib.sha256(Path(LASER).read_bytes()).hexdigest():
        failures.append("compiler changed during check")
    if proof_hash != hashlib.sha256(checker.read_bytes()).hexdigest():
        failures.append("Lean checker changed during check")
    results.update(checks=checks, failures=failures)
    if mode not in (["build"], ["targets"]):
        aggregate(rows)
    dest = WORK / "joined-build.json" if mode else Path("joined.json")
    if mode == ["joined"]:
        dest = WORK / "joined-merge.json"
    if mode == ["targets"]:
        dest = WORK / "joined-targets.json"
    dest.write_text(json.dumps(results, indent=2) + "\n")
    if failures:
        raise SystemExit("Combined check failed: " + ", ".join(failures))

if __name__ == "__main__":
    main()
