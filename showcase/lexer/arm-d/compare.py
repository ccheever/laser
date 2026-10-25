#!/usr/bin/env python3
"""[inferred] Local, unofficial lane-E integration runner; never contacts another machine."""
# @ref LLP 0002.003#36-benchmark-discipline — equality first, interleaved local runs, bytes consumed
import argparse
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import platform
import statistics
import subprocess
import sys


def run(exe, *args):
    result = subprocess.run([str(exe), *map(str, args)], capture_output=True, check=False)
    if result.returncode:
        raise ValueError(f"{exe} {args}: exit {result.returncode}\n{result.stderr.decode(errors='replace')}")
    return result.stdout, result.stderr.decode(errors="replace")


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    here = Path(__file__).resolve().parent
    root = here.parents[2]
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--arm-d", type=Path, default=here / "target/release/arm-d")
    parser.add_argument("--arm-b", type=Path, default=here.parent / "arm-b/target/release/lexer_arm_b")
    parser.add_argument("--fixtures", type=Path, default=root / "ladder/02-lexer/fixtures")
    parser.add_argument("--dev", type=Path, action="append", required=True)
    parser.add_argument("--iters", type=int, default=15)
    parser.add_argument("--warmup", type=int, default=5)
    parser.add_argument("--rounds", type=int, default=3)
    parser.add_argument("--equality-only", action="store_true")
    args = parser.parse_args()
    if min(args.iters, args.rounds) < 1 or args.warmup < 0:
        parser.error("positive iters/rounds and nonnegative warmup required")
    arm_d = args.arm_d.resolve()
    info, audit = run(arm_d, "--image-info")
    info = json.loads(info)
    if info["standin"]:
        raise ValueError("STANDIN IS NOT THE LEXER: refusing goldens, dev equality, and speed ratio")
    arm_b = args.arm_b.resolve()
    before = {"b": digest(arm_b), "d": digest(arm_d)}
    goldens, golden_audit = run(arm_d, "--goldens", args.fixtures.resolve())
    files = [path.resolve(strict=True) for path in args.dev]
    inputs = {str(path): digest(path) for path in files}
    # Check every dev file before any timing. Both modes come from common/.
    for path in files:
        for mode in ["--spans", "--project"]:
            b, _ = run(arm_b, mode, path)
            d, _ = run(arm_d, mode, path)
            if b != d:
                at = next((i for i, (x, y) in enumerate(zip(b, d)) if x != y), min(len(b), len(d)))
                raise ValueError(f"{path}: {mode} differs at byte {at}; b={len(b)} bytes, d={len(d)}")
    print(json.dumps({"kind": "equality", "official": False, "utc": datetime.now(timezone.utc).isoformat(),
        "machine": platform.node(), "image": info, "executable_sha256": before,
        "input_sha256": inputs, "goldens": goldens.decode().strip(), "audit": audit + golden_audit}), flush=True)
    if not args.equality_only:
        for path in files:
            samples = {"b": [], "d": []}
            observations = set()
            for round_number in range(args.rounds):
                order = [("b", arm_b), ("d", arm_d)] if round_number % 2 == 0 else [("d", arm_d), ("b", arm_b)]
                for arm, exe in order:
                    data, loaded_audit = run(exe, "--bench", path, "--iters", args.iters, "--warmup", args.warmup)
                    row = json.loads(data)
                    if row["ns_median"] <= 0:
                        raise ValueError("nonpositive timing")
                    observations.add((row["bytes"], row["bytes_consumed"], row["tokens"], row["refusals"]))
                    samples[arm].append(row["ns_median"])
                    print(json.dumps({"kind": "sample", "official": False, "round": round_number,
                        "arm": arm, "measurement": row, "audit": loaded_audit}), flush=True)
            if len(observations) != 1:
                raise ValueError(f"{path}: benchmark observations differ: {observations}")
            b_ns = statistics.median(samples["b"])
            d_ns = statistics.median(samples["d"])
            print(json.dumps({"kind": "unofficial_ratio", "official": False, "file": str(path),
                "b_ns": b_ns, "d_ns": d_ns, "latency_d_over_b": d_ns / b_ns,
                "throughput_d_over_b": b_ns / d_ns, "bytes_consumed": next(iter(observations))[1]}), flush=True)
    after = {"b": digest(arm_b), "d": digest(arm_d)}
    if after != before or any(digest(path) != inputs[str(path)] for path in files):
        raise ValueError("executable or input changed during comparison; discard these results")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError) as error:
        print(error, file=sys.stderr)
        sys.exit(1)
