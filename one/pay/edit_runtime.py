"""Exploratory parse/end timing across the two frozen maintenance edits.

@ref LLP 0068.037.000#what-to-measure — matched caller work, checked paths and duplicate control.
"""
import argparse
import ctypes
import datetime
import hashlib
import json
import os
from pathlib import Path
import shutil
import statistics
import subprocess as sp
import sys
import tempfile
import time

import bench
from edits import prepare
import reader

HERE = Path(__file__).resolve().parent
WORK = [("posts", 8), ("prose", 8), ("small", 20000), ("slashes", 256)]


def command(args, timeout=120):
    p = sp.run([str(x) for x in args], capture_output=True, text=True, timeout=timeout)
    if p.returncode:
        raise RuntimeError(f"command failed ({p.returncode}): {p.stderr[-1800:]}")
    return p.stdout


def preflight(library, inputs, phase):
    lib = ctypes.CDLL(str(library))
    P, U, S = ctypes.c_void_p, ctypes.c_uint32, ctypes.c_size_t
    for name, args, result in [("probe", [P, S, U], U), ("json_parse", [P, P, S], U),
                               ("json_root", [P], U), ("json_write", [P, U, P], U),
                               ("json_copy", [P, P, S], U), ("json_end", [P], None), ("json_end_out", [P], None)]:
        f = getattr(lib, name)
        f.argtypes, f.restype = args, result
    probe = b'abc/xx"'
    assert lib.probe(probe, len(probe), 0) == (3 if phase == "step2" else 6), "scanner predicate differs"
    names = [n for n, _ in WORK] + ["invalid_control", "invalid_escape", "invalid_tail"]
    for name in names:
        raw = (inputs / "texts" / name).read_bytes()
        text = ctypes.create_string_buffer(raw)
        doc, out = ctypes.create_string_buffer(256), ctypes.create_string_buffer(256)
        try:
            code = lib.json_parse(doc, text, len(raw))
            assert (code != 0) == name.startswith("invalid"), name
            if not code:
                n = lib.json_write(doc, lib.json_root(doc), out)
                target = ctypes.create_string_buffer(n + 1)
                assert lib.json_copy(out, target, n) == n, name
                assert json.loads(target.raw[:n]) == json.loads(raw), name
            assert text.raw[:len(raw)] == raw, "input changed"
        finally:
            lib.json_end_out(out)
            lib.json_end(doc)
        assert doc.raw == bytes(256) and out.raw == bytes(256), "cleanup state"
    return {"reader_cases": len(names), "size_t_ABI": True, "slash_stop": phase == "step2"}


def qualify(out, info):
    text = (out / info["c_file"]).read_text()
    width = all(x in text for x in ("top0: while (end0 - i >= 16)", "i = end1 - 16"))
    paths = reader.paths(out / info["file"], dict(os.environ))
    if not width or not all(paths.values()):
        raise ValueError("checked16 body width or actual linked reader/probe path lost")
    return {"library_sha256": bench.digest(out / info["file"]), "checked_width": 16, "paths": paths,
            "inspector_sha256": bench.digest(HERE / "reader.py")}


def run(root, contention, release=None):
    root.mkdir(mode=0o700)
    corpus = bench.module("edit_runtime_corpus", bench.PERF / "corpus.py")
    corpus_info = corpus.generate(root / "inputs")
    body = bytes(47 if i % 8 == 7 else 97 for i in range(8192))
    slash = root / "inputs/texts/slashes"
    slash.write_bytes(b'"' + body + b'"')
    corpus_info["documents"]["slashes"] = {"bytes": slash.stat().st_size, "sha256": bench.digest(slash),
                                              "content_bytes": 8192, "slash_every": 8}
    result = {"status": "exploratory supplemental replay; no promotion", "date_utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
              "base_revision": command(["git", "-C", bench.ROOT, "rev-parse", "HEAD"]).strip(),
              "load_before_prepare": os.getloadavg(), "contention": contention, "corpus": corpus_info,
              "workloads": dict(WORK), "arms": {}, "preflight": {}, "acceptance": {},
              "clang": command(["clang", "--version"]).splitlines()[0],
              "method": "41 paired shuffled blocks, 3 warmup blocks, CLOCK_THREAD_CPUTIME_ID; same json_parse/json_end per call; size_t Laser ABI; 10000 deterministic bootstrap resamples of paired median ratios",
              "limits": "Finite correctness checks and B/BL native path inspection, no general translation proof. No performance promotion; no memory/allocation measurement in this supplement."}
    for phase in ("initial", "duplicate", "step1", "step2"):
        folder = root / phase
        prepare(folder, "initial" if phase == "duplicate" else phase, False)
        out = root / (phase + "-build")
        out.mkdir(mode=0o700)
        info = bench.laser(folder / "json.lsr", out, "checked16")
        if info["selected"] != "checked16":
            raise ValueError(f"{phase}: expected checked16 path lost")
        info["linked_qualification"] = qualify(out, info)
        text = (out / info["c_file"]).read_text()
        if "size_t n_text" not in text:
            raise ValueError("size_t reader ABI absent")
        info["build_stderr"] = info["build_stderr"].replace(str(root), "SCRATCH")
        library = out / info["file"]
        result["arms"][phase] = info
        result["preflight"][phase] = json.loads(command([sys.executable, "-B", __file__, "--preflight", library, root / "inputs", phase], 45))
        if phase.startswith("step"):
            checked = json.loads(command([sys.executable, "-B", HERE / "tasks/checker_size_t.py", "--phase", phase[-1], library], 40))
            if not checked.get("passed"):
                raise ValueError("frozen phase acceptance failed")
            result["acceptance"][phase] = checked
    if result["arms"]["initial"]["c_sha256"] != result["arms"]["duplicate"]["c_sha256"]:
        raise ValueError("independently built duplicate emitted different C")
    result["duplicate_control"] = "independent source generation, fresh proof/build caches and native build; identical emitted C required"
    clock = root / "clock"
    command(["clang", "-std=c11", "-O3", "-Wall", "-Wextra", "-Werror", bench.PERF / "clock.c", "-o", clock])
    result["harness_sha256"] = {str(p.relative_to(bench.ROOT)): bench.digest(p) for p in
                                [Path(__file__), HERE / "edits.py", HERE / "changes.json", bench.PERF / "clock.c", bench.PERF / "corpus.py", HERE / "bench.py"]}
    if release:
        print(json.dumps({"prepared": True, "waiting_for_release": str(release)}), flush=True)
        waiting = time.monotonic()
        while not release.exists():
            if time.monotonic() - waiting > 600:
                raise TimeoutError("timing coordination deadline")
            time.sleep(1)
        result["coordination_wait_seconds"] = time.monotonic() - waiting
    result["load_before_timing"] = os.getloadavg()
    start, raw = time.monotonic(), []
    pairs = HERE / "edit-pairs.jsonl"
    with pairs.open("w") as stream:
        for work, repetitions in WORK:
            args = [clock, "reader", root / "inputs/texts" / work, 0, 41, repetitions]
            for phase in ("initial", "duplicate", "step1", "step2"):
                library = root / (phase + "-build/checked16.dylib")
                args += [phase, "laser", library]
            for line in command(args, 80).splitlines():
                row = dict(json.loads(line), workload=work, mode="reader")
                raw.append(row)
                stream.write(json.dumps(row, separators=(",", ":")) + "\n")
            stream.flush()
    result["timing_wall_seconds"] = time.monotonic() - start
    result["load_after_timing"] = os.getloadavg()
    result["summary"] = {}
    for work, _ in WORK:
        by = {phase: {r["block"]: r for r in raw if r["workload"] == work and r["arm"] == phase}
              for phase in ("initial", "duplicate", "step1", "step2")}
        if any(len(rows) != 41 for rows in by.values()):
            raise ValueError("incomplete paired blocks")
        summary = {}
        for phase, rows in by.items():
            summary[phase] = {"median_ns_per_call": statistics.median(r["nanoseconds"] / r["calls"] for r in rows.values()),
                              "ratio_vs_initial": bench.estimate([rows[i]["nanoseconds"] / by["initial"][i]["nanoseconds"] for i in range(41)])}
        summary["step2_vs_step1"] = bench.estimate([by["step2"][i]["nanoseconds"] / by["step1"][i]["nanoseconds"] for i in range(41)])
        result["summary"][work] = summary
    result["raw_samples"] = len(raw)
    result["raw_sha256"] = bench.digest(pairs)
    return result


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] == "--preflight":
        print(json.dumps(preflight(Path(sys.argv[2]), Path(sys.argv[3]), sys.argv[4])))
    else:
        parser = argparse.ArgumentParser(description=__doc__)
        parser.add_argument("--contention", required=True, help="record timing coordination and any remaining host contention")
        parser.add_argument("--release-file", type=Path, help="prepare first, then wait for coordinator to create this timing release")
        args = parser.parse_args()
        os.umask(0o077)
        with tempfile.TemporaryDirectory(prefix="laser-edit-runtime-") as temp:
            result = run(Path(temp) / "trial", args.contention, args.release_file)
        (HERE / "edit-runtime.json").write_text(json.dumps(result, indent=2) + "\n")
        print(json.dumps({"status": result["status"], "timing_wall_seconds": result["timing_wall_seconds"], "samples": result["raw_samples"]}))
