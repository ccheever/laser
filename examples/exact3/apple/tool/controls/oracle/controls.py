"""Group gate. Share the lead's verified replay and Rust overlay machinery."""
import csv
from hashlib import sha256
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys

sys.path.insert(0, str(Path("oracle").resolve()))
import check
import compiler_guard
import drivers
import integration
import hook_vectors
import mutations
import plan
import platforms
import replay
import targets
from adapter import answers

group = Path("controls")
work = check.work
fixtures = group / "oracle/fixtures.jsonl"


def dependencies():
    root = Path(os.environ.get("AT_BASE_SNAPSHOTS", "../../base/snapshot"))
    latest = max(p for p in root.iterdir() if p.is_dir() and p.name.isdigit())
    for path in Path("vendor/base").glob("*.lsrk"):
        if path.read_bytes() != (latest / path.name).read_bytes():
            raise ValueError(f"{path} differs from snapshot {latest.name}")
    print("Shared base matches", latest.name, flush=True)
    shared = sha256(Path("types.lsrk").read_bytes()).hexdigest()
    if shared not in Path("PLAN.md").read_text():
        raise ValueError("shared types changed")
    return dict(snapshot=latest.name, types_sha256=shared)


def harvest():
    command = check.harvest()
    example = check.tree / "apple/tool/examples/controls_fixtures.rs"
    shutil.copyfile(group / "oracle/fixtures.rs", example)
    args = ["cargo", "run", "--offline", "--locked", "-p", "exact-apple-tool", "--example", example.stem]
    with (work / "fixtures.log").open("w") as log:
        actual = subprocess.check_output(args, cwd=check.tree, stderr=log)
    example.unlink()
    if actual != fixtures.read_bytes():
        raise ValueError("gesture fixtures differ from committed Rust results")
    generated = check.compare_generated()
    return dict(commands=[command, " ".join(args)], generated=generated)


def both(name, source, tests, count):
    native = check.suite(name + ".lsrk", source + "\n" + tests, count)
    path = name + "_wasm.lsrk"
    (work / path).write_text(source + "\n" + tests.replace("pub fn test_", "@export_abi\npub fn test_"))
    build = check.compile_k(path, "--target=wasm32", "-o", name + ".wasm")
    args = ["node", "oracle/wasm.js", str(work / (name + ".wasm")), str(count)]
    result = check.run(args).strip()
    if result != f"{count} Wasm replays":
        raise ValueError(result)
    print(name, result, flush=True)
    return dict(native=native, wasm_build=build, wasm_passed=count,
                wasm_command=" ".join(args).replace(str(work), "$AT_WORK"))


def portable(source):
    checks, tests = hook_vectors.hooks()
    cases = both("replay", source, tests, checks)
    count, typed = hook_vectors.tables()
    tables = both("tables", plan.program(), typed, count)
    return dict(vectors=checks - 1, cases=cases, borrowed_and_materialized=tables), tests


def inventory():
    paths = next(r["paths"].split(",") for r in csv.DictReader(
        Path("GROUPS.tsv").read_text().splitlines(), delimiter="\t") if r["group"] == "controls")
    rows = list(csv.DictReader((group / "coverage.csv").read_text().splitlines()))
    if sorted(paths) != sorted(row["rust_path"] for row in rows):
        raise ValueError("coverage differs from controls assignment")
    for row in rows:
        for item in row["k_paths"].split():
            path = (group / item).resolve()
            path.relative_to(Path.cwd())
            if not path.is_file():
                raise ValueError(f"missing K source {item} for {row['rust_path']}")
        rust = Path(os.environ["RUST_TREE"]) / row["rust_path"]
        if len(rust.read_bytes().splitlines()) != int(row["rust_lines"]):
            raise ValueError(rust)
    table = check.inventory.coverage_path("controls")
    if table != group / "coverage.csv":
        raise ValueError(f"lead selected {table}")
    root = Path("coverage.csv")
    duplicates = []
    if root.exists():
        duplicates = [r["rust_path"] for r in csv.DictReader(root.read_text().splitlines())
                      if r["rust_path"] in paths]
    return dict(files=len(rows), lines=sum(int(row["rust_lines"]) for row in rows),
                selected=str(table), duplicate_parent_rows=duplicates)


def main():
    mode = sys.argv[1:]
    if mode not in ([], ["build"], ["bench"]):
        raise SystemExit("usage: ./check.sh [build|bench]")
    identity = compiler_guard.identity()
    deps = dependencies()
    source = replay.assemble(work)
    (work / "apple_tool.lsrk").write_text(source)
    build = check.compile_k("apple_tool.lsrk", "--static-lib", "libat.a", "--emit-abi", "abi")
    if mode == ["bench"]:
        from samples import measure
        measure()
        compiler_guard.verify(identity)
        return
    result, tests = portable(source)
    if mode == ["build"]:
        drivers.textarea(both, False)
        drivers.gestures(both, False)
        compiler_guard.verify(identity)
        return
    target = targets.rust_os()
    report = dict(**identity, target_os=target, exact3_pin=os.environ["EXACT3_PIN"], host=platform.platform(),
                  rustc=check.run(["rustc", "--version"]).strip(), inventory=inventory(), dependencies=deps,
                  rung1=build, rung2=result, rung3=dict(claimed=False))
    try:
        result["rust"] = harvest()
        result["s2"] = drivers.textarea(both, True, target)
        result["gestures"] = drivers.gestures(both, True)
        directed = mutations.directed(source, tests)
        result["seeds"] = directed["refused"]
        result["seed_identity"] = directed["identity"]
        result["seed_command"] = check.native_report.command("mutant.lsrk")
        result["survey"] = mutations.survey()
        result["answer_checks"] = answers.verify(source)
        result["platforms"] = platforms.probe()
        report["rung3"] = integration.integrate(target)
        compiler_guard.verify(identity)
    except Exception as exc:
        report["error"] = str(exc).replace(str(work), "$AT_WORK")
        raise
    finally:
        (group / "evidence.json").write_text(json.dumps(report, indent=2) + "\n")
    if not report["rung3"]["passed_comparison"]:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
