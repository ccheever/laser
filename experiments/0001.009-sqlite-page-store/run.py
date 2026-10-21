#!/usr/bin/env python3
"""Build and run the bounded page-store campaign on one assigned machine."""

import argparse
import datetime
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import statistics
import subprocess
import sys
import time


def utc_now():
    return datetime.datetime.now(datetime.timezone.utc).isoformat()


def hashes(base):
    paths = [base / "PLAN.md", base / "run.py"]
    for folder in ("native", "oracle"):
        paths.extend(path for path in (base / folder).rglob("*")
                     if path.is_file() and "__pycache__" not in path.parts)
    return {str(path.relative_to(base)): hashlib.sha256(path.read_bytes()).hexdigest()
            for path in sorted(paths)}


def benchmark(output, binary, run):
    fixture_path = output / "campaign/sqlite-fixture.json"
    if not fixture_path.exists():
        return {"valid": False, "budget_met": False, "errors": ["missing SQLite fixture"]}
    expected = json.loads(fixture_path.read_text())["new"]
    baseline = output / "campaign"
    observations, errors = [], []
    styles = ("direct", "callback", "scoped")
    for repeat in range(5):
        order = styles[repeat % 3:] + styles[:repeat % 3]
        for style in order:
            directory = output / "bench-data" / f"{repeat}-{style}"
            directory.mkdir(parents=True)
            for name in ("store.db", "store.journal"):
                shutil.copy2(baseline / ("initial-" + name), directory / name)
            label = f"bench-{repeat}-{style}"
            success = run(label, [binary, "--dir", directory, "--command", "bench", "--style", style])
            try:
                report = json.loads((output / (label + ".log")).read_text())
                if not success or not report.get("ok") or report.get("rows") != expected:
                    errors.append(label + ": logical result differs from SQLite")
                if report["metrics"]["access_payload_copies"] != 0:
                    errors.append(label + ": access introduced page payload copies")
                if any(report["resources"].values()):
                    errors.append(label + ": resources remain after close")
                observations.append({"repeat": repeat, "style": style, "report": report})
            except (ValueError, KeyError) as error:
                errors.append(label + ": " + str(error))
    counters = ("allocations", "allocation_bytes", "peak_bytes", "reads", "writes",
                "read_bytes", "write_bytes", "syncs", "truncates", "page_lookups",
                "cache_hits", "evictions", "reservations", "validations", "splits",
                "access_payload_copies", "algorithm_record_copy_bytes", "journal_copy_bytes")
    if observations:
        reference = observations[0]["report"]
        for observation in observations:
            report = observation["report"]
            if report["digest"] != reference["digest"]:
                errors.append("benchmark digests disagree")
            for counter in counters:
                if report["metrics"].get(counter) != reference["metrics"].get(counter):
                    errors.append(observation["style"] + ": unmatched counter " + counter)
    summary = {}
    for style in styles:
        values = [x["report"]["elapsed_ns"] for x in observations if x["style"] == style]
        if len(values) == 5 and min(values) > 0:
            summary[style] = {"median_ns": statistics.median(values), "min_ns": min(values),
                              "max_ns": max(values), "repetitions": len(values)}
        else:
            errors.append(style + ": missing or invalid timing samples")
    ratios = {style: summary[style]["median_ns"] / summary["direct"]["median_ns"]
              for style in ("callback", "scoped") if style in summary and "direct" in summary}
    result = {"valid": not errors, "budget_met": len(ratios) == 2 and all(v <= 1.25 for v in ratios.values()),
              "budget_ratio": 1.25, "ratio_to_direct": ratios, "summary": summary,
              "errors": sorted(set(errors)), "observations": observations,
              "scope": "native open, one durable transaction, 19200 permuted lookups, scan, close; no Fire execution"}
    (output / "benchmark.json").write_text(json.dumps(result, indent=2) + "\n")
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", required=True, type=Path,
                        help="New directory; previous evidence is never replaced")
    args = parser.parse_args()
    base = Path(__file__).resolve().parent
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    build = output / "build"
    build.mkdir()
    metadata_path = output / "metadata.json"
    before = hashes(base)
    metadata = {
        "schema": "fire-page-store-run-v1", "started_utc": utc_now(),
        "supervisor_pid": os.getpid(), "host": platform.node(),
        "platform": platform.platform(), "python": sys.version,
        "cores": os.cpu_count(), "load_before": list(os.getloadavg()),
        "disk_before": shutil.disk_usage(base)._asdict(),
        "source_sha256": before, "commands": [],
    }

    def save():
        metadata_path.write_text(json.dumps(metadata, indent=2) + "\n")

    def run(label, argv, timeout=60, env=None):
        record = {"label": label, "argv": [str(arg) for arg in argv],
                  "started_utc": utc_now(), "timeout_seconds": timeout,
                  "load_before": list(os.getloadavg())}
        metadata["commands"].append(record)
        start = time.perf_counter()
        with (output / (label + ".log")).open("w") as log:
            try:
                child = subprocess.Popen(record["argv"], cwd=base, stdout=log,
                                         stderr=subprocess.STDOUT, env=env)
            except OSError as error:
                record.update(error=str(error), exit=None)
                save()
                return False
            record["pid"] = child.pid
            save()
            print(json.dumps({"started": label, "pid": child.pid}), flush=True)
            try:
                child.wait(timeout=timeout)
            except subprocess.TimeoutExpired:
                record["timeout"] = True
                child.terminate()
                try:
                    child.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    child.kill()
                    child.wait()
            record["exit"] = child.returncode
        record["seconds"] = time.perf_counter() - start
        record["finished_utc"] = utc_now()
        record["load_after"] = list(os.getloadavg())
        save()
        print(json.dumps({"finished": label, "exit": child.returncode,
                          "seconds": record["seconds"]}), flush=True)
        return child.returncode == 0 and not record.get("timeout")

    environment = [
        ("uname", ["uname", "-a"]), ("memory", ["free", "-b"]),
        ("compiler", ["clang++", "--version"]),
        ("filesystem", ["findmnt", "-T", str(base), "-o", "SOURCE,FSTYPE,OPTIONS", "-n"]),
    ]
    for name, argv in environment:
        run(name, argv)

    sources = [base / "native" / name for name in ("store.cpp", "page_store.cpp")]
    compiler = ["clang++", "-std=c++17", "-Wall", "-Wextra", "-Wpedantic"]
    optimized = build / "page_store"
    sanitized = build / "page_store_sanitized"
    optimized_ok = run("compile-optimized", compiler + ["-O2", "-DNDEBUG"]
                       + sources + ["-o", optimized], timeout=120)
    sanitizer_flags = ["-O1", "-g", "-fsanitize=address,undefined", "-fno-omit-frame-pointer"]
    sanitized_ok = run("compile-sanitized", compiler + sanitizer_flags
                       + sources + ["-o", sanitized], timeout=120)
    c_object = build / "c_host.o"
    c_ok = run("compile-c-host", ["clang", "-std=c11", "-O1", "-g",
               "-fsanitize=address,undefined", "-fno-omit-frame-pointer", "-c",
               base / "native/c_host.c", "-o", c_object], timeout=120)
    c_binary = build / "c_host"
    c_link_ok = c_ok and run("link-c-host", compiler + sanitizer_flags
                            + [base / "native/store.cpp", c_object, "-o", c_binary], timeout=120)
    sanitizer_env = dict(os.environ, ASAN_OPTIONS="detect_leaks=1:halt_on_error=1",
                         UBSAN_OPTIONS="halt_on_error=1:print_stacktrace=1")
    init_ok = sanitized_ok and run("sanitizer-init", [sanitized,
        "--dir", output / "sanitizer-data", "--command", "init"], env=sanitizer_env)
    if init_ok:
        shutil.copytree(output / "sanitizer-data", output / "c-host-data")
    c_run_ok = c_link_ok and init_ok and run("c-host", [c_binary, output / "c-host-data"],
                                          env=sanitizer_env)
    sanitizer_ok = init_ok and run("sanitizer-selftest", [sanitized,
        "--dir", output / "sanitizer-data", "--command", "selftest"], env=sanitizer_env)
    campaign_ok = optimized_ok and run("campaign", [sys.executable,
        base / "oracle/run.py", "--binary", optimized,
        "--sanitizer-binary", sanitized, "--output", output / "campaign"],
        timeout=1800, env=sanitizer_env)
    campaign_summary = {}
    try:
        campaign_summary = json.loads((output / "campaign/observations.json").read_text())
    except (OSError, ValueError) as error:
        metadata["campaign_observation_error"] = str(error)
    metadata["campaign"] = {name: campaign_summary.get(name) for name in ("ok", "complete", "all_controls_detected", "counts")}
    campaign_ok = campaign_ok and campaign_summary.get("ok") is True and campaign_summary.get("complete") is True and campaign_summary.get("all_controls_detected") is True
    measurements = benchmark(output, optimized, run) if campaign_ok else {
        "valid": False, "budget_met": False, "errors": ["correctness campaign did not pass"]}
    metadata["benchmark"] = {name: measurements.get(name) for name in ("valid", "budget_met", "ratio_to_direct", "errors")}
    metadata["binaries"] = {
        path.name: {"sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
                    "bytes": path.stat().st_size}
        for path in (optimized, sanitized, c_binary) if path.is_file()
    }
    metadata["source_sha256_after"] = hashes(base)
    metadata["sources_unchanged"] = before == metadata["source_sha256_after"]
    metadata["load_after"] = list(os.getloadavg())
    metadata["finished_utc"] = utc_now()
    metadata["correctness_pass"] = bool(optimized_ok and sanitized_ok and c_run_ok and sanitizer_ok
                                        and campaign_ok and metadata["sources_unchanged"])
    metadata["pass"] = bool(metadata["correctness_pass"] and measurements["valid"] and measurements["budget_met"])
    save()
    print(json.dumps({"finished": "page-store", "pass": metadata["pass"]}), flush=True)
    return 0 if metadata["pass"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
