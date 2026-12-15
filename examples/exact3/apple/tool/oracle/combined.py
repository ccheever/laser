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
import published
from projections import declarations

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
                if not path.is_relative_to(ROOT) or path.suffix != ".lsrk":
                    raise ValueError(f"bad production path {group}/{name}")
                yield path
    else:
        yield from sorted(folder.glob("*.lsrk"))


def graph(groups):
    """Flatten private dependencies once. Keep the public layout as a sibling."""
    frozen = ROOT / "types.lsrk"
    labels = set(re.findall(r"^pub record (\w+):", frozen.read_text(), re.M))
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
        for line in declarations(path, data.decode()).splitlines():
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
            dep = next((p.resolve() for p in candidates if p.is_file()), None)
            if not dep or not dep.is_relative_to(ROOT):
                raise ValueError(f"{path.relative_to(ROOT)} cannot resolve {name}")
            add(dep, group)
        paths.append(str(path.relative_to(ROOT)))
        # The compiler chooses one indentation convention per file.
        # Convert only complete indentation levels in the scratch unit.
        pieces.append(re.sub(r"^(?:  )+", lambda m: "\t"*(len(m[0])//2),
                             "\n".join(body), flags=re.M))
    for group in groups:
        for path in sources(group):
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
    ok, total = map(int, re.search(r"LEAN (\d+)/(\d+)", run.stdout).groups())
    print(f"Joined {len(paths)} source files from {groups}, Lean {ok}/{total}", flush=True)
    return dict(groups=groups, order=paths, command="laser " + " ".join(cmd[1:]),
                sha256=hashlib.sha256(source.encode()).hexdigest(), approved=ok, residual=total-ok)


def integration_failures(record):
    # Diagnostics records the stock and linked failures separately.
    # Keep the exact commands and test counts, without host-local paths
    # or multi-page captured output from the copied workspace.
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
        return subprocess.call([sys.executable, "-B", "oracle/check.py", *arguments])
    if group == "selection":
        return subprocess.call(["./check.sh", *arguments], cwd=ROOT / group)
    # A group's own script can refresh that group's evidence. Never write
    # its checkout from the lead lane. Copy the shared files with it.
    with tempfile.TemporaryDirectory(prefix=group+"-", dir=WORK) as scratch:
        clone = Path(scratch) / "apple/tool"
        shutil.copytree(ROOT, clone, symlinks=True, ignore=shutil.ignore_patterns(".git", "__pycache__"))
        env = os.environ.copy()
        env.pop("AT_WORK", None)
        # LLD 21 cannot read the arm64e.x1 target in macOS 27 stubs.
        # Apply the same native SDK choice as records and lead replays.
        if env.get("AT_SDKROOT"):
            env["SDKROOT"] = env["AT_SDKROOT"]
            # AppKit tests invoke Swift at run time. They need the
            # active Xcode SDK, including the macOS 27 NSView methods.
            # A native Cargo runner changes only the child environment.
            if sys.platform == "darwin" and not os.environ.get("SDKROOT"):
                arch = "AARCH64" if os.uname().machine == "arm64" else "X86_64"
                env.setdefault(f"CARGO_TARGET_{arch}_APPLE_DARWIN_RUNNER", "/usr/bin/env -u SDKROOT")
        env.update(CARGO_TARGET_DIR=str(WORK / "groups" / group), TMPDIR=scratch)
        Path(env["CARGO_TARGET_DIR"]).mkdir(parents=True, exist_ok=True)
        evidence = clone / group / "evidence.json"
        previous = evidence.stat().st_mtime_ns if evidence.is_file() else None
        status = subprocess.call(["bash", "check.sh", *arguments], cwd=clone / group, env=env)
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
    headers = Path("coverage.csv").read_text().splitlines()[0].split(",")
    combined = []
    for item in rows:
        group = item["group"]
        path = Path("coverage.csv") if group == "controls" else Path(group) / "coverage.csv"
        local = {}
        if path.is_file():
            for row in csv.DictReader(path.read_text().splitlines()):
                if group != "controls":
                    row["k_paths"] = " ".join(
                        (ROOT / group / p).resolve().relative_to(ROOT).as_posix()
                        for p in row["k_paths"].split())
                local[row["rust_path"]] = row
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


def main():
    mode = sys.argv[1:]
    snapshots = published.verify(ROOT)
    if mode == ["bench"]:
        raise SystemExit(run_group("controls", mode))
    if mode not in ([], ["build"], ["joined"], ["integrate"]):
        raise SystemExit("usage: ./check.sh [build|joined|bench|integrate]")
    rows = manifest()
    groups = [row["group"] for row in rows if list(sources(row["group"]))]
    # A coordinated compiler update can replace the executable while
    # a mutation sweep is still running. Do not accept a mixed run.
    compiler = hashlib.sha256(Path(LASER).read_bytes()).hexdigest()
    results = {"compiler_sha256": compiler, "base": snapshots, "compiler_pin": os.environ["K_PIN"], "exact3_pin": os.environ["EXACT3_PIN"]}
    failures = []
    try:
        results["records"] = records.verify(WORK / "records")
        print("Cross-module record checks", results["records"], flush=True)
        results["joined"] = build(groups)
    except Exception as err:
        print("Joined graph:", err, file=sys.stderr, flush=True)
        failures.append("joined")
    checks = {}
    for row in rows:
        group = row["group"]
        launcher = Path(group) / "check.sh"
        if group != "controls" and not launcher.exists():
            if group in groups and mode != ["build"]:
                print("Missing checker for", group, flush=True)
                failures.append(group)
            continue
        if mode == ["joined"]:
            # Repeat every landed writer's check on a merge. The lead's
            # two long mutation sweeps run in the full check separately.
            args = ["build"] if group in ("controls", "selection") else []
        else:
            args = mode if group == "controls" or mode == ["build"] else []
        print("Checking", group, flush=True)
        details = {}
        try:
            status = run_group(group, args, details)
        except OSError as err:
            print(f"Checking {group} failed to start: {err}", file=sys.stderr, flush=True)
            status = 1
        checks[group] = {"command": " ".join(
            (["python3", "-B", "oracle/check.py"] if group == "controls" else [group+"/check.sh"]) + args),
            "exit": status, **details}
        if status:
            failures.append(group)
    if mode != ["build"] and "selection" in groups and "joined" not in failures:
        import linked
        try:
            results["linked"] = linked.check()
            results["selection_probe"] = json.loads((WORK / "joined/field-probe.json").read_text())
            if any(s["exit"] or not s["passed"] for s in results["linked"]):
                failures.append("linked")
        except Exception as err:
            print(f"Joined adapters failed: {err}", file=sys.stderr, flush=True)
            failures.append("linked")
    if compiler != hashlib.sha256(Path(LASER).read_bytes()).hexdigest():
        failures.append("compiler changed during check")
    results.update(checks=checks, failures=failures)
    if mode != ["build"]:
        aggregate(rows)
    dest = WORK / "joined-build.json" if mode else Path("joined.json")
    if mode == ["joined"]:
        dest = WORK / "joined-merge.json"
    dest.write_text(json.dumps(results, indent=2) + "\n")
    if failures:
        raise SystemExit("Combined check failed: " + ", ".join(failures))

if __name__ == "__main__":
    main()
