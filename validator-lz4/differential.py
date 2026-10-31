#!/usr/bin/env python3
"""[inferred] Compare complete decoded bytes, retaining every raw API gap.
The harness exports its existing case generator; this file supplies no decoder.
"""
import argparse
from collections import Counter
from contextlib import ExitStack
import hashlib
import json
import os
from pathlib import Path
import struct
import subprocess

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
HARNESS = ROOT / "showcase/decomp/harness/target/release/decomp-harness"
LEAN = HERE / ".lake/build/bin/lz4-spec"
GUARD = Path.home() / "projects/laser-lanes/_orch/lean-guard.py"
ARMS = ("a-rust", "d-words", "b-safe")


def sha(path):
    with open(path, "rb") as f:
        digest = hashlib.sha256()
        for chunk in iter(lambda: f.read(1 << 20), b""):
            digest.update(chunk)
        return digest.hexdigest()


def exact(f, n):
    data = f.read(n)
    if len(data) != n:
        raise ValueError(f"truncated {f.name}: expected {n}, got {len(data)}")
    return data


def word(f):
    return struct.unpack("<Q", exact(f, 8))[0]


def result(f):
    accept = exact(f, 1)[0]
    n = word(f)
    if accept not in (0, 1) or (not accept and n):
        raise ValueError(f"invalid result header in {f.name}")
    return exact(f, n) if accept else None


def corpus_records(list_path):
    """[inferred] Expected generated-case order, verified against original bytes."""
    for line in list_path.read_text().splitlines():
        if not line:
            continue
        pack_path, original_path = map(Path, line.split("\t"))
        original = original_path.read_bytes()
        offset = 0
        with open(pack_path, "rb") as f:
            if exact(f, 4) != b"L4S0":
                raise ValueError("bad pack magic")
            count = struct.unpack("<I", exact(f, 4))[0]
            for i in range(count):
                n, decoded = struct.unpack("<II", exact(f, 8))
                src = exact(f, n)
                expected = original[offset:offset + decoded]
                if len(expected) != decoded:
                    raise ValueError("pack decoded length exceeds original")
                offset += decoded
                yield src, decoded, f"{pack_path}:{i}", expected
                yield src, max(0, decoded - 1), "every block capacity one short", None
                if i == 0 or i + 1 == count:
                    yield src, max(0, decoded - 1), "capacity one short", None
                    for cut in (0, 1, 2, n // 2, max(0, n - 1)):
                        if cut < n:
                            yield src[:cut], decoded, "corpus truncation", None
            if f.read(1):
                raise ValueError("trailing pack bytes")
        if offset != len(original):
            raise ValueError("original bytes not fully covered")


def raw_class(src):
    """[inferred] Classify gaps only, never decide acceptance or compute output.
    Find explicit zero offsets by walking the format's length fields. The strict
    spec and each arm have already made their own independent decisions.
    """
    p = 0
    while p < len(src):
        token = src[p]
        p += 1
        lit = token >> 4
        if lit == 15:
            while p < len(src):
                b = src[p]
                p += 1
                lit += b
                if b != 255:
                    break
        p += lit
        if p == len(src):
            return "ending-conditions"
        if p + 2 > len(src):
            return "unclassified"
        off = int.from_bytes(src[p:p + 2], "little")
        p += 2
        if off == 0:
            return "offset-zero"
        if token & 15 == 15:
            while p < len(src):
                b = src[p]
                p += 1
                if b != 255:
                    break
    return "unclassified"


def compare(args):
    raw = args.raw.resolve()
    output = args.output.resolve()
    gaps_path = output.with_name(output.stem + "-raw-disagreements.jsonl")
    differences = []
    counts = {a: Counter() for a in ("lean", *ARMS)}
    gaps = Counter()
    labels = Counter()
    generated = iter(corpus_records(args.list))
    generated_done = False
    corpus_blocks = corpus_bytes = 0
    with ExitStack() as stack:
        cases = stack.enter_context(open(raw / "cases.bin", "rb"))
        names = stack.enter_context(open(raw / "labels.txt"))
        streams = {a: stack.enter_context(open(raw / f"{a}.bin", "rb"))
                   for a in ("lean", *ARMS)}
        gap_file = stack.enter_context(open(gaps_path, "w"))
        count = word(cases)
        for i in range(count):
            cap, n = word(cases), word(cases)
            src = exact(cases, n)
            label = names.readline().rstrip("\n")
            if not label:
                raise ValueError("missing case label")
            labels[label if ":" not in label else "generated block"] += 1
            got = {a: result(f) for a, f in streams.items()}
            for a, out in got.items():
                counts[a]["accepted" if out is not None else "refused"] += 1
                if out is not None:
                    counts[a]["decoded_bytes"] += len(out)
                    if len(out) > cap:
                        differences.append({"case": i, "arm": a, "kind": "capacity"})
            if not generated_done:
                try:
                    gsrc, gcap, glabel, expected = next(generated)
                except StopIteration:
                    generated_done = True
                else:
                    if (src, cap, label) != (gsrc, gcap, glabel):
                        raise ValueError(f"generated corpus coverage/order mismatch at {i}")
                    if expected is not None:
                        corpus_blocks += 1
                        corpus_bytes += len(expected)
                        if got["lean"] != expected:
                            differences.append({"case": i, "kind": "original corpus bytes"})
            for a in ("a-rust", "d-words"):
                if got[a] != got["lean"]:
                    differences.append({"case": i, "arm": a, "label": label,
                                        "capacity": cap, "input_hex": src.hex(),
                                        "lean_hex": None if got["lean"] is None else got["lean"].hex(),
                                        "arm_hex": None if got[a] is None else got[a].hex()})
            if got["b-safe"] != got["lean"]:
                kind = raw_class(src)
                gaps[kind] += 1
                record = {"case": i, "class": kind, "label": label, "capacity": cap,
                          "input_hex": src.hex(),
                          "lean_hex": None if got["lean"] is None else got["lean"].hex(),
                          "raw_hex": None if got["b-safe"] is None else got["b-safe"].hex()}
                gap_file.write(json.dumps(record, separators=(",", ":")) + "\n")
                if got["lean"] is not None or got["b-safe"] is None or kind == "unclassified":
                    differences.append({"case": i, "kind": "unexpected raw gap", **record})
        if not generated_done:
            try:
                next(generated)
                raise ValueError("uncovered generated corpus block")
            except StopIteration:
                pass
        for f in (cases, *streams.values()):
            if f.read(1):
                raise ValueError(f"trailing transport bytes: {f.name}")
        if names.read():
            raise ValueError("trailing case labels")
    sources = [HERE / "Main.lean", *sorted((HERE / "Lz4Spec").glob("*.lean")),
               HERE / "differential.py", HERE / "lean-toolchain", HERE / "lakefile.toml",
               *sorted((ROOT / "showcase/decomp/harness/src").glob("*.rs"))]
    packs = [Path(line.split("\t")[0]) for line in args.list.read_text().splitlines() if line]
    report = {
        "status": "[observed] Complete byte comparison; strict format adjudicates raw API gaps.",
        "cases": count, "corpus_blocks": corpus_blocks, "corpus_decoded_bytes": corpus_bytes,
        "strict_comparisons": count * 2, "unexpected_disagreements": differences,
        "results": {a: dict(c) for a, c in counts.items()},
        "raw_reference_disagreements": dict(gaps),
        "every_raw_disagreement": gaps_path.name,
        "raw_disagreements_sha256": sha(gaps_path),
        "case_categories": dict(labels),
        "sha256": {
            "sources": {str(p.relative_to(ROOT)): sha(p) for p in sources},
            "executables": {"lean": sha(LEAN), "harness": sha(HARNESS)},
            "transport": {p.name: sha(p) for p in sorted(raw.glob("*.bin"))},
            "corpus_list": sha(args.list),
            "packs": {p.name: sha(p) for p in packs},
            "contract": sha(ROOT / "showcase/decomp/CONTRACT.md"),
            "block_format": sha(ROOT / "showcase/decomp/bench/raw/supplied/lz4-1.10.0/doc/lz4_Block_format.md"),
        },
    }
    output.write_text(json.dumps(report, indent=2, sort_keys=True) + "\n")
    print(json.dumps({k: report[k] for k in ("cases", "corpus_blocks", "strict_comparisons",
                                            "unexpected_disagreements", "raw_reference_disagreements")}, indent=2))
    return bool(differences)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--list", type=Path,
                        default=ROOT / "showcase/decomp/bench/raw/generated/all.txt")
    parser.add_argument("--raw", type=Path, default=HERE / "raw/differential")
    parser.add_argument("--output", type=Path, default=HERE / "agreement.json")
    parser.add_argument("--compare-only", action="store_true")
    args = parser.parse_args()
    args.list = args.list.resolve()
    args.raw = args.raw.resolve()
    if not args.compare_only:
        subprocess.run([str(HARNESS), "--spec-dump", str(args.list), str(args.raw)],
                       cwd=ROOT, check=True)
        env = {**os.environ, "LAKE_JOBS": "1", "LEAN_NUM_THREADS": "1"}
        subprocess.run(["python3", str(GUARD), str(args.raw / "lean.log"), str(LEAN),
                        "--batch", str(args.raw / "cases.bin"), str(args.raw / "lean.bin")],
                       cwd=HERE, env=env, check=True)
    return compare(args)


if __name__ == "__main__":
    raise SystemExit(main())
