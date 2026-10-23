#!/usr/bin/env python3
"""Fresh complete-branch proof, independent Pilot checks, and failure controls.

Research evidence only: this runner adds no production verifier or CI gate.
"""
from __future__ import annotations

import argparse
import copy
import gzip
import hashlib
import importlib.metadata
import json
import os
import platform
import random
import re
import resource
import subprocess
import sys
import time
from pathlib import Path

import z3

from semantics import canonical_hash, concrete_batch, load_ir

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
EXPERIMENT = HERE.parent
SOURCE = ROOT / "examples/key_encoder/codec.lsr"
BRIDGE = EXPERIMENT / "bridge/target/debug/codec-bridge"
ORACLE = HERE / "pilot/target/debug/complete-pilot-oracle"
LASER = ROOT / "target/debug/laser"


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def save(path, value):
    Path(path).write_text(json.dumps(value, indent=2) + "\n")


def inputs():
    paths = [SOURCE, ROOT / "Cargo.toml", ROOT / "Cargo.lock", ROOT / "std/prelude.lsr"]
    for directory in (ROOT / "crates", EXPERIMENT / "bridge", HERE):
        paths.extend(p for p in directory.rglob("*") if p.is_file()
                     and not {"target", "raw", "__pycache__"}.intersection(p.relative_to(directory).parts)
                     and not (directory == HERE and "reuse" in p.relative_to(directory).parts)
                     and p.suffix in (".rs", ".py", ".lsr", ".toml", ".lock", ".json", ".jsonl"))
    package = Path(z3.__file__).parent
    paths += [Path(sys.executable).resolve()]
    paths += [p for p in package.rglob("*") if p.is_file() and p.suffix in (".py", ".dylib", ".so")]
    return {str(path.relative_to(ROOT)) if path.is_relative_to(ROOT) else str(path): sha(path)
            for path in sorted(set(paths))}


class Run:
    def __init__(self, output):
        self.output = output
        self.commands = []

    def command(self, name, command, stdin=None, timeout=300):
        start = time.perf_counter()
        before = resource.getrusage(resource.RUSAGE_CHILDREN)
        stdout, stderr = self.output / (name + ".stdout.log"), self.output / (name + ".stderr.log")
        with stdout.open("w") as out, stderr.open("w") as err:
            process = subprocess.Popen([str(arg) for arg in command], cwd=ROOT,
                                       stdin=subprocess.PIPE if stdin is not None else subprocess.DEVNULL,
                                       stdout=out, stderr=err, text=True)
            timed_out = False
            try:
                process.communicate(stdin, timeout=timeout)
            except subprocess.TimeoutExpired:
                timed_out = True
                process.kill()
                process.communicate()
        after = resource.getrusage(resource.RUSAGE_CHILDREN)
        result = {"name": name, "command": [str(arg) for arg in command], "pid": process.pid,
                  "exit": process.returncode, "timed_out": timed_out,
                  "wall_seconds": time.perf_counter() - start,
                  "child_cpu_seconds": after.ru_utime + after.ru_stime - before.ru_utime - before.ru_stime,
                  "children_cumulative_peak_rss_bytes": after.ru_maxrss * (1 if sys.platform == "darwin" else 1024),
                  "stdout": str(stdout), "stderr": str(stderr)}
        self.commands.append(result)
        save(self.output / "commands.json", self.commands)
        print(json.dumps({"step": name, "exit": result["exit"], "seconds": round(result["wall_seconds"], 3)}), flush=True)
        return result


def read_json(path):
    try:
        return json.loads(Path(path).read_text())
    except (OSError, ValueError):
        return None


def valid_report(report, ir, command):
    if command["exit"] != 0 or command["timed_out"] or not isinstance(report, dict):
        return False
    if report.get("schema") != "laser-codec-complete-proof-report-v1" or report.get("status") is not None:
        return False
    if report.get("source") != ir["source"] or report.get("ir_sha256") != ir["ir_sha256"]:
        return False
    goals = report.get("goals", [])
    if len(goals) != 7 or {g.get("goal") for g in goals} != {"G0" + str(i) for i in range(1, 8)}:
        return False
    queries = report.get("queries", [])
    by_name = {q.get("name"): q for q in queries}
    if len(by_name) != len(queries):
        return False
    for goal in goals:
        names = goal.get("queries", [])
        if not names or any(name not in by_name for name in names):
            return False
        if goal.get("status") == "proved" and any(by_name[name].get("status") != "proved" for name in names):
            return False
    for key in ("query_artifact", "semantics_artifact"):
        artifact = report.get(key, {})
        path = Path(artifact.get("path", ""))
        if not path.is_file() or sha(path) != artifact.get("sha256"):
            return False
    return True


def all_proved(report, ir, command):
    expected = {"nonvacuity." + name for name in (
        "decode-entry", "normal", "truncated", "large-length-overflow",
        "high-cursor-overflow", "roundtrip", "output-prefix", "abstract-capacity")}
    return (valid_report(report, ir, command)
            and all(g["status"] == "proved" for g in report["goals"])
            and report.get("nonvacuity", {}).get("status") == "satisfiable"
            and set(report.get("nonvacuity", {}).get("queries", [])) == expected
            and {q["name"] for q in report["queries"] if q.get("query_kind") == "nonvacuity"} == expected
            and all(q["status"] == "satisfiable" for q in report["queries"] if q.get("query_kind") == "nonvacuity"))


def cases():
    rng = random.Random(20261023)
    low, high = -(1 << 63), (1 << 63) - 1
    integers = {low, low + 1, -1, 0, 1, high - 1, high}
    for bit in range(0, 64, 4):
        for sign in (-1, 1):
            for delta in (-1, 0, 1):
                value = sign * (1 << bit) + delta
                if low <= value <= high:
                    integers.add(value)
    integers.update(rng.randint(low, high) for _ in range(40))
    result = [{"kind": "encode", "n": str(n), "output": prefix}
              for n in sorted(integers) for prefix in ([], [0, 255, 2, 128])]
    old_values = [{"kind": "Null"}, {"kind": "Bool", "value": True},
                  {"kind": "Int", "value": str(low)}, {"kind": "String", "value": "prefix\u0000\u03bb"}]
    payloads = [[0] * 8, [255] * 8, [128] + [0] * 7, [127] + [255] * 7]
    payloads += [[rng.randrange(256) for _ in range(8)] for _ in range(32)]
    for n in sorted(integers):
        payloads.append(list((n + (1 << 63)).to_bytes(8, "big")))
    for prefix in ([], [9, 8], [0, 1, 1, 3, 97, 0, 0]):
        for payload in payloads:
            for suffix in ([], [255, 0, 17]):
                result.append({"kind": "decode", "input": prefix + [2] + payload + suffix,
                               "offset": str(len(prefix) + 1), "output": old_values})
        for length in range(8):
            result.append({"kind": "decode", "input": prefix + [2] + payloads[2][:length],
                           "offset": str(len(prefix) + 1), "output": old_values})
    return {"seed": 20261023, "cases": result}


def replace_once(source, old, new):
    if old not in source:
        raise ValueError("mutation anchor missing: " + old)
    return source.replace(old, new, 1)


def variants(source):
    yield "original", source, "proved"
    renamed = source
    for old, new in (("offset", "cursor"), ("high", "first_byte"), ("n", "number"), ("i", "step")):
        renamed = re.sub(r"\b" + old + r"\b", new, renamed)
    yield "rename", renamed, "proved"
    yield "reassociate", replace_once(source, "n * 256 + input[offset] as i64", "input[offset] as i64 + n * 256"), "proved"
    yield "redundant_guard", replace_once(source, "let high = (input[offset]", "if false { return None }\n        let high = (input[offset]"), "proved"
    changes = [
        ("guard9", "input.len() - offset < 8", "input.len() - offset < 9"),
        ("guard7", "input.len() - offset < 8", "input.len() - offset < 7"),
        ("absolute_high_index", "let high = (input[offset]", "let high = (input[0]"),
        ("absolute_loop_index", "n * 256 + input[offset]", "n * 256 + input[0]"),
        ("absolute_cursor_branch", "let high = (input[offset]", "let high = (input[if offset == 1 { offset } else { 0 }]"),
        ("wrong_order", "((7 - i) * 8) as i64", "(i * 8) as i64"),
        ("wrong_tag", "out.push(2)", "out.push(3)"),
        ("extra_append", "out.push(2)", "out.push(2)\n        out.push(2)"),
        ("wrong_multiplier", "n * 256 + input[offset]", "n * 255 + input[offset]"),
        ("overflow_sensitive", "n * 256 + input[offset] as i64", "(n + input[offset] as i64) * 256"),
        ("encoder_partial_trap", "((7 - i) * 8) as i64", "if i == 3 { 64 as i64 } else { ((7 - i) * 8) as i64 }"),
        ("early_none", "if input.len() - offset < 8", "if offset > 1 { return None }\n        if input.len() - offset < 8"),
        ("erase_prefix", "values.push(Value.Int(n))", "values = List.empty()\n        values.push(Value.Int(n))"),
    ]
    for name, old, new in changes:
        expected = "rejected" if name == "erase_prefix" else "not_proved" if name == "wrong_multiplier" else "counterexample"
        yield name, replace_once(source, old, new), expected
    yield "unsupported_effect", replace_once(source, "out.push(2)", "assert(true)\n        out.push(2)"), "rejected"


def compare(actual, model):
    keys = ("status", "trap", "offset", "output", "input")
    if not isinstance(actual, dict) or len(actual.get("cases", [])) != len(model["cases"]):
        return [{"error": "oracle result count/schema mismatch"}]
    return [{"case": i, "actual": {k: left.get(k) for k in keys}, "model": {k: right.get(k) for k in keys}}
            for i, (left, right) in enumerate(zip(actual["cases"], model["cases"]))
            if any(left.get(k) != right.get(k) for k in keys)]


def failure_controls(run, ir_path, baseline_report, baseline_command):
    ir = load_ir(ir_path)
    controls = []
    def record(name, passed, **details):
        controls.append({"name": name, "passed": bool(passed), **details})
    for name, alter in (("missing_goal", lambda r: r["goals"].pop()),
                        ("unknown", lambda r: r["goals"][0].update(status="unknown")),
                        ("unproved_query", lambda r: r["queries"][0].update(status="unknown")),
                        ("stale_ir", lambda r: r.update(ir_sha256="0" * 64)),
                        ("vacuous", lambda r: r["nonvacuity"].update(status="unestablished"))):
        changed = copy.deepcopy(baseline_report)
        alter(changed)
        record(name, not all_proved(changed, ir, baseline_command), kind="classifier regression")
    record("failed_launch_with_old_report", not all_proved(baseline_report, ir, {"exit": 1, "timed_out": False}), kind="classifier regression")
    record("malformed_report", not all_proved([], ir, baseline_command), kind="classifier regression")
    stale_source = run.output / "stale-source.lsr"
    stale_source.write_text(Path(ir["source"]["path"]).read_text())
    stale = copy.deepcopy(ir)
    stale["source"]["path"] = str(stale_source)
    stale["ir_sha256"] = canonical_hash({k: v for k, v in stale.items() if k != "ir_sha256"})
    stale_path = run.output / "stale.ir.json"
    save(stale_path, stale)
    stale_source.write_text(stale_source.read_text() + "\n// changed after extraction\n")
    report_path = run.output / "stale.proof.json"
    command = run.command("stale-proof", [sys.executable, HERE / "proofs.py", "--ir", stale_path, "--output", report_path])
    record("actual_changed_source", command["exit"] != 0 and not all_proved(read_json(report_path), stale, command), kind="executed control")
    report_path = run.output / "timeout.proof.json"
    command = run.command("timeout-proof", [sys.executable, HERE / "proofs.py", "--ir", ir_path, "--output", report_path, "--timeout-ms", "1"])
    report = read_json(report_path)
    record("actual_timeout", not all_proved(report, ir, command) and any(q.get("status") == "unknown" for q in (report or {}).get("queries", [])), kind="executed control")
    # -S omits site-packages. Even an old valid report at the output path cannot
    # make the failed current process a successful verification.
    report_path = run.output / "missing-z3.proof.json"
    save(report_path, baseline_report)
    command = run.command("missing-z3", [sys.executable, "-S", HERE / "proofs.py", "--ir", ir_path, "--output", report_path])
    record("actual_missing_solver_with_old_report", command["exit"] != 0 and not all_proved(read_json(report_path), ir, command), kind="executed control")
    save(run.output / "failure-controls.json", controls)
    return controls


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", required=True)
    parser.add_argument("--only", help="comma-separated development subset; never a complete result")
    args = parser.parse_args()
    output = Path(args.output).resolve()
    output.mkdir(parents=True, exist_ok=False)
    run = Run(output)
    started = time.time()
    before = inputs()
    save(output / "inputs-before.json", before)
    builds = []
    for name, manifest in (("bridge", EXPERIMENT / "bridge/Cargo.toml"), ("oracle", HERE / "pilot/Cargo.toml"), ("laser", ROOT / "Cargo.toml")):
        builds.append(run.command(name + "-build", ["cargo", "build", "--manifest-path", manifest]))
    if any(c["exit"] != 0 for c in builds):
        save(output / "summary.json", {"status": "build-failed", "commands": run.commands})
        return 1
    probe = run.command("numeric-primitives", [ORACLE, "--primitive-probes"])
    full_source = run.command("whole-source-pilot", [LASER, "test", ROOT / "examples/key_encoder"])
    request = cases()
    save(output / "cases.json", request)
    results = []
    baseline = None
    baseline_actual = None
    selected = set(args.only.split(",")) if args.only else None
    for name, source, expected in variants(SOURCE.read_text()):
        if selected is not None and name not in selected:
            continue
        path = output / (name + ".lsr")
        path.write_text(source)
        extraction = run.command(name + ".extract", [sys.executable, EXPERIMENT / "bridge/extract.py", "--complete", path])
        result = {"name": name, "expected": expected, "source_sha256": sha(path), "passed": False}
        results.append(result)
        if extraction["exit"] != 0:
            result.update(extraction="rejected", passed=expected == "rejected")
            continue
        ir_path = output / (name + ".ir.json")
        ir_path.write_bytes(Path(extraction["stdout"]).read_bytes())
        ir = load_ir(ir_path)
        result["ir_sha256"] = ir["ir_sha256"]
        oracle = run.command(name + ".pilot", [ORACLE, path], json.dumps(request))
        actual = read_json(oracle["stdout"])
        model = concrete_batch(ir, request)
        (output / (name + ".model.json.gz")).write_bytes(gzip.compress(json.dumps(model).encode(), mtime=0))
        mismatches = compare(actual, model)
        save(output / (name + ".comparison.json"), {"cases": len(request["cases"]), "mismatches": mismatches,
             "compared": ["status", "trap", "absolute offset", "exact output including prefix", "input frame"],
             "not_compared": ["span (different expression-level locations)", "reads/pushes (not public Pilot traces)"]})
        result["correspondence"] = oracle["exit"] == 0 and not mismatches
        result["mismatches"] = len(mismatches)
        if name == "original":
            baseline_actual = actual
        changed = compare(actual, baseline_actual) if baseline_actual else []
        result["native_differences_from_original"] = len(changed)
        if changed and "case" in changed[0]:
            index = changed[0]["case"]
            save(output / (name + ".native-counterexample.json"),
                 {"case": request["cases"][index], "original": baseline_actual["cases"][index],
                  "mutated": actual["cases"][index], "kind": "actual Pilot source comparison; not a replay of the solver model"})
        proof_path = output / (name + ".proof.json")
        proof = run.command(name + ".proof", [sys.executable, HERE / "proofs.py", "--ir", ir_path,
                                               "--output", proof_path, "--timeout-ms", "5000"], timeout=180)
        report = read_json(proof_path)
        valid = valid_report(report, ir, proof)
        result["goals"] = {g["goal"]: g["status"] for g in (report or {}).get("goals", [])}
        result["proof_report_valid"] = valid
        expectation = all_proved(report, ir, proof) if expected == "proved" else (
            valid and bool(changed) and any(g["status"] in (
                ("counterexample", "unknown") if expected == "not_proved" else ("counterexample",))
                for g in report["goals"]))
        result["passed"] = result["correspondence"] and expectation and expected != "rejected"
        if name == "original":
            baseline = (ir_path, report, proof)
        save(output / "progress.json", results)
    controls = failure_controls(run, *baseline) if baseline else []
    after = inputs()
    save(output / "inputs-after.json", after)
    bindings = {str(path.relative_to(ROOT)): sha(path) for path in (BRIDGE, ORACLE, LASER)}
    status = ("passed" if results and all(r["passed"] for r in results) and controls and all(c["passed"] for c in controls)
              and before == after and all(c["exit"] == 0 for c in (probe, full_source)) and not args.only else "incomplete-or-failed")
    summary = {"schema": "laser-complete-experiment-v1", "status": status,
               "started_unix": started, "wall_seconds": time.time() - started,
               "python": platform.python_version(), "python_binary_sha256": sha(Path(sys.executable).resolve()),
               "z3_package": importlib.metadata.version("z3-solver"), "binaries": bindings,
               "input_manifest_unchanged": before == after, "input_files": len(before),
               "cases_per_variant": len(request["cases"]), "variants": results, "failure_controls": controls,
               "full_source_pilot": full_source, "numeric_primitive_probes": probe,
               "cost_scope": "measured execution wall and child CPU; cumulative child peak RSS is not per-command peak; authoring and review costs reported separately",
               "commands": run.commands}
    save(output / "summary.json", summary)
    print(json.dumps({"status": status, "output": str(output), "cases": len(request["cases"]), "variants": len(results)}))
    return 0 if status == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())
