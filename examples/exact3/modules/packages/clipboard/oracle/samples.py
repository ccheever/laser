"""Bind a mutation sample to its K source, exercised cases and raw results."""
from collections import defaultdict
import hashlib
import json
from pathlib import Path
from replay import replay


def digest(text):
    return hashlib.sha256(text.encode()).hexdigest()


def fingerprints():
    # Use per-case K with a local ordinal. Inserting an unrelated row in
    # vectors.jsonl only renumbers tests, without changing their bodies.
    parts = defaultdict(list)
    for row in map(json.loads, Path("oracle/vectors.jsonl").read_text().splitlines()):
        parts[row[0]].extend(replay([row]))
    # These are the three separately maintained corpora. The general
    # cases, helpers, private tests and execution harness apply to all.
    groups = {
        "tracker.lsrk": {"tracker", "path"},
        "png.lsrk": {"png"},
        "crc.lsrk": {"crc", "png"},
    }
    shared = set(parts).difference(*groups.values())
    common = [Path("oracle", name).read_text() for name in
              ("private.lsrk", "track_test.lsrk", "fault.py", "wasm.js")]
    common.append(Path("order").read_text())
    support = digest("\n".join(common))
    for path in sorted(Path(".").glob("*.lsrk")):
        selected = shared | groups.get(path.name, set())
        cases = "\n".join(test for op in sorted(selected) for test in parts[op])
        yield path, dict(source_sha256=digest(path.read_text()),
                         tests_sha256=digest(support + cases))


def outcomes():
    by_file = defaultdict(list)
    header, *rows = Path("oracle/kmutate.tsv").read_text().splitlines()
    for line in rows:
        by_file[line.split("\t")[0]].append(line)
    return header, by_file


def receipt(inputs, lines, pin):
    return dict(inputs, compiler_pin=pin, seeded=len(lines),
                results_sha256=digest("\n".join(lines)))
