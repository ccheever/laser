#!/usr/bin/env python3
"""[inferred] Reproduce exact span/kind comparisons with all four existing arms."""
import argparse
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import struct
import subprocess
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
ARMS = ["a-rust", "b-simdjson", "c-o3", "c-o0"]
HEADER = struct.Struct("<BQQ")


def sha256(path):
    with Path(path).open("rb") as source:
        digest = hashlib.sha256()
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
        return digest.hexdigest()


def run(command, log, *, cwd=HERE, env=None):
    with log.open("w") as output:
        subprocess.run([str(x) for x in command], cwd=cwd, env=env,
                       stdout=output, stderr=subprocess.STDOUT, check=True)


def record(source):
    header = source.read(HEADER.size)
    if len(header) != HEADER.size:
        raise ValueError("truncated differential record header")
    flag, length, count = HEADER.unpack(header)
    projection, kinds = source.read(length), source.read(count)
    if flag not in (0, 1) or len(projection) != length or len(kinds) != count:
        raise ValueError("invalid or truncated differential record")
    if not flag and (length or count):
        raise ValueError("refusal with a partial tape")
    return bool(flag), projection, kinds


def first_difference(a, b):
    return next((i for i, (x, y) in enumerate(zip(a, b)) if x != y), min(len(a), len(b)))


def compare(raw, corpus, harness, output):
    paths = (raw / "cases/all.txt").read_text().splitlines()
    metadata = [json.loads(line) for line in (raw / "cases/cases.jsonl").read_text().splitlines()]
    if len(paths) != len(metadata):
        raise ValueError("input/metadata count mismatch")
    streams = {"JsonSpec": (raw / "lean.bin").open("rb")}
    streams.update({arm: (raw / f"arms/{arm}.bin").open("rb") for arm in ARMS})
    counts = {name: Counter() for name in streams}
    groups = Counter()
    disagreements = []
    corpus_paths = set(corpus.read_text().splitlines())
    corpus_seen = set()
    input_digest = hashlib.sha256()
    try:
        for index, (path, meta) in enumerate(zip(paths, metadata)):
            if index != meta["index"]:
                raise ValueError("metadata ordering mismatch")
            group = "corpus" if path in corpus_paths else meta["label"]
            groups[group] += 1
            if group == "corpus":
                corpus_seen.add(path)
            data = Path(path).read_bytes()
            input_digest.update(struct.pack("<Q", len(data)))
            input_digest.update(data)
            records = {name: record(stream) for name, stream in streams.items()}
            expected = meta["expected"]
            for name, value in records.items():
                valid, projection, kinds = value
                counts[name]["accepted" if valid else "rejected"] += 1
                counts[name]["projection_bytes"] += len(projection)
                counts[name]["numeric_events"] += len(kinds)
                if expected is not None and valid != expected:
                    disagreements.append({"index": index, "label": meta["label"],
                        "arm": name, "field": "directed_expectation", "expected": expected,
                        "actual": valid})
                baseline = records["JsonSpec"]
                if name == "JsonSpec":
                    continue
                if valid != baseline[0]:
                    disagreements.append({"index": index, "label": meta["label"],
                        "arm": name, "field": "acceptance", "JsonSpec": baseline[0], "arm_accepts": valid})
                elif valid:
                    for field, actual, wanted in [("canonical_projection", projection, baseline[1]),
                                                  ("numeric_kinds", kinds, baseline[2])]:
                        if actual != wanted:
                            offset = first_difference(actual, wanted)
                            disagreements.append({"index": index, "label": meta["label"],
                                "arm": name, "field": field, "first_offset": offset,
                                "arm_length": len(actual), "spec_length": len(wanted),
                                "arm_bytes": actual[offset:offset+32].hex(),
                                "spec_bytes": wanted[offset:offset+32].hex()})
        if corpus_seen != corpus_paths:
            raise ValueError("the complete source corpus was not compared")
        if any(stream.read(1) for stream in streams.values()):
            raise ValueError("trailing differential records")
    finally:
        for stream in streams.values():
            stream.close()
    result = {
        "provenance": "observed", "cases": len(paths), "corpus_files": len(corpus_seen),
        "comparisons_with_JsonSpec": len(paths) * len(ARMS),
        "byte_equality": "entire canonical projection and entire numeric-kind side channel",
        "groups": dict(groups), "results": {name: dict(value) for name, value in counts.items()},
        "input_bytes_sha256": input_digest.hexdigest(), "corpus_list_sha256": sha256(corpus),
        "lean_executable_sha256": sha256(HERE / ".lake/build/bin/json-spec"),
        "harness_executable_sha256": sha256(harness),
        "spec_source_sha256": {str(p.relative_to(HERE)): sha256(p)
            for p in sorted((HERE / "JsonSpec").glob("*.lean"))},
        "disagreements": disagreements,
    }
    output.write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps({"cases": len(paths), "corpus_files": len(corpus_seen),
                      "disagreements": len(disagreements)}))
    return bool(disagreements)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--compare-only", action="store_true")
    parser.add_argument("--extra-edges", action="store_true")
    parser.add_argument("--raw", type=Path, default=HERE / "raw")
    parser.add_argument("--output", type=Path, default=HERE / "agreement.json")
    parser.add_argument("--harness", type=Path, default=ROOT / "showcase/json/harness/target/release/json-harness")
    parser.add_argument("--corpus", type=Path, default=ROOT / "showcase/json/bench/raw/generated/all.txt")
    parser.add_argument("--guard", type=Path,
                        default=Path.home() / "projects/laser-lanes/_orch/lean-guard.py")
    args = parser.parse_args()
    raw, corpus, harness = args.raw.resolve(), args.corpus.resolve(), args.harness.resolve()
    raw.mkdir(parents=True, exist_ok=True)
    if not args.compare_only:
        run([harness, "--spec-cases", corpus, raw / "cases"], raw / "export.log")
        if args.extra_edges:
            from edge_cases import append
            print("extra directed cases:", append(raw / "cases"), flush=True)
        run([harness, "--spec-dump", raw / "cases/all.txt", raw / "arms"], raw / "arms.log")
        env = dict(os.environ, LAKE_JOBS="1", LEAN_NUM_THREADS="1")
        run([sys.executable, args.guard, raw / "lean-differential.log",
             HERE / ".lake/build/bin/json-spec", "--batch", raw / "cases/all.txt", raw / "lean.bin"],
            raw / "lean-guard.log", env=env)
    return compare(raw, corpus, harness, args.output)


if __name__ == "__main__":
    sys.exit(main())
