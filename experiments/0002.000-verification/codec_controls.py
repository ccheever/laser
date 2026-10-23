#!/usr/bin/env python3
"""Regression controls for the review-found frozen codec boundary gaps."""
from __future__ import annotations

import argparse
import copy
import json
import tempfile
import time
from pathlib import Path
from unittest import mock

import codec_proofs
from codec_terms import MAX_I64, MIN_I64, decode_int, encode_int, ir_hash, load_ir


def expect_rejected(ir, mutate, directory, name):
    changed = copy.deepcopy(ir)
    mutate(changed)
    path = directory / (name + ".json")
    path.write_text(json.dumps(changed))
    try:
        load_ir(path)
    except (ValueError, KeyError) as error:
        return {"name": name, "status": "passed", "rejection": str(error), "ir_sha256": ir_hash(changed)}
    return {"name": name, "status": "FAILED-accepted", "ir_sha256": ir_hash(changed)}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--ir", required=True)
    parser.add_argument("--output", required=True)
    args = parser.parse_args()
    start = time.perf_counter()
    ir = load_ir(args.ir)
    controls = []
    with tempfile.TemporaryDirectory(prefix="laser-codec-review-controls-") as scratch:
        directory = Path(scratch)
        def length9(value):
            value["decode"]["required_remaining"] = 9
            value["decode"]["check"][3] = ["int", 9]
        controls.append(expect_rejected(ir, length9, directory, "remaining-nine"))
        controls.append(expect_rejected(ir, lambda value: value["decode"]["check"].__setitem__(3, ["int", 9]),
                                        directory, "inconsistent-length-check"))
        def literal_index(value):
            value["decode"]["high"][2][2] = ["index", ["var", "input"], ["int", 1]]
        controls.append(expect_rejected(ir, literal_index, directory, "literal-input-index"))
        def other_base(value):
            value["decode"]["high"][2][2] = ["index", ["var", "high"], ["var", "offset"]]
        controls.append(expect_rejected(ir, other_base, directory, "noncanonical-index-base"))
        def direct_offset(value):
            value["decode"]["high"] = ["binary", "+", value["decode"]["high"], ["cast", "i64", ["var", "offset"]]]
        controls.append(expect_rejected(ir, direct_offset, directory, "direct-absolute-offset"))
        def direct_input(value):
            value["decode"]["high"] = ["var", "input"]
        controls.append(expect_rejected(ir, direct_input, directory, "direct-input-value"))
        for name, mutate in (("evaluator-literal-index-defense", literal_index),
                             ("evaluator-direct-offset-defense", direct_offset)):
            changed = copy.deepcopy(ir)
            mutate(changed)
            try:
                decode_int(changed, [128, 0, 0, 0, 0, 0, 0, 0])
            except ValueError as error:
                controls.append({"name": name, "status": "passed", "rejection": str(error)})
            else:
                controls.append({"name": name, "status": "FAILED-accepted"})
    for package, library in (("0.0.0", "4.15.3"), ("4.15.3.0", "0.0.0")):
        with mock.patch.object(codec_proofs.importlib.metadata, "version", return_value=package), \
                mock.patch.object(codec_proofs.z3, "get_version_string", return_value=library):
            try:
                codec_proofs.require_solver_version()
            except RuntimeError as error:
                controls.append({"name": "solver-pin-" + package + "-" + library, "status": "passed", "rejection": str(error)})
            else:
                controls.append({"name": "solver-pin", "status": "FAILED-accepted"})
    vectors = [MIN_I64, MIN_I64 + 1, -256, -1, 0, 1, 255, MAX_I64 - 1, MAX_I64]
    okay = all(decode_int(ir, encode_int(ir, n)[1:]) == n for n in vectors)
    controls.append({"name": "original-concrete-roundtrips", "status": "passed" if okay else "FAILED", "inputs": vectors})
    controls.append({"name": "actual-solver-pin", "status": "passed", "package": codec_proofs.require_solver_version()})
    report = {"schema": "laser-codec-review-controls-v1", "review_fix_round": 1,
              "ir_sha256": ir_hash(ir), "controls": controls,
              "status": "passed" if all(c["status"] == "passed" for c in controls) else "FAILED",
              "wall_seconds": time.perf_counter() - start}
    Path(args.output).write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({"status": report["status"], "controls": len(controls), "output": args.output}))
    raise SystemExit(0 if report["status"] == "passed" else 1)


if __name__ == "__main__":
    main()
