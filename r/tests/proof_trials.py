"""Bounded progress and byte-write trials: python3 -B r/tests/proof_trials.py [--ibex PATH]."""
import argparse
import json
import os
import statistics
import subprocess as sp
import sys
import tempfile
import time
from unittest.mock import patch
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import laser
import stops
from lawful import as_functions
from names import LONG


def previous(words):
    ways = ["0"] + [f"{c} {way} {x}" for c, x in words for way in "><"]
    ways += [f"{c} {one}= {x} && {b} {two}= {y} && ({c} != {x} || {b} != {y})"
             for i, (c, x) in enumerate(words[:8]) for b, y in words[:i] for one in "><" for two in "><"]
    return ways


def results(path, names, ranking):
    # Exercise the same classification as stops, including back, call depth
    # and timeouts. Bypass the answer cache to measure each solver run.
    timings = {}
    def fresh(cbmc, text, seconds):
        answer, elapsed = ask(text)
        timings[text] = elapsed
        return answer, False
    with patch.object(stops, "rankings", ranking), patch.object(stops, "known", fresh):
        data = stops.look(laser.CBMC, path, sorted(names), [], 5)
    assert set(data.asked) == set(data.got) == names
    assert all(isinstance(a, dict) and not a.get("late") for a in data.got.values())
    return data, {n: timings[t] for n, t in data.asked.items()}


def ask(text):
    start = time.monotonic()
    got = stops.answer(laser.CBMC, text, 5)
    assert isinstance(got, dict), got
    return got, time.monotonic() - start


def progress():
    gained = {"reset", "reversed", "exits", "walk"}
    bad = {"stutter", "cycle", "one_branch", "wrapped"}
    names = gained | bad | {"single", "product"}
    for rank, expected in [(previous, bad | gained), (stops.rankings, bad)]:
        data, _ = results(HERE / "proof_progress.lsrr", names, rank)
        assert set(data.told) == expected, data.told
        for name in expected:
            assert any(int(c) >> 24 == LONG for c, *_ in data.got[name]["open"]), name
    assert len(stops.rankings([(f"n{i}", f"old{i}") for i in range(20)])) == 265
    print("Four new closures, four required open loops, two preserved closures, at most 224 orderings")


def heaps():
    done = sp.run([sys.executable, "-B", HERE.parent / "laser.py", "check", HERE / "heap_writes.lsrr", "--seconds", "5"], capture_output=True, text=True)
    assert done.returncode == 1, done.stdout + done.stderr
    for name in ("read_written", "outside", "fields", "boundaries", "wide_end"):
        assert f"{name}: proved" in done.stdout, done.stdout + done.stderr
    for name in ("wrong_byte", "wrong_overlap"):
        assert f"{name}: the assert is false" in done.stdout, done.stdout + done.stderr
    for name in ("large_cast", "unknown_call", "overlap_alias"):
        assert f"{name}: not looked at. Open:" in done.stdout, done.stdout + done.stderr
    model = stops.Model(HERE / "heap_writes.lsrr")
    as_functions(model, ["wrong_byte", "wrong_overlap"])
    for name in ("wrong_byte", "wrong_overlap"):
        got, _ = ask(stops.question(model, model.decls[name]))
        assert got["open"], (name, got)
    print(done.stdout)
    print("both false byte laws also remain open to the prover")


def compare(path):
    # Real consumer controls include already closed counted loops and genuinely unbounded wrapped probes.
    names = {"until", "s_more", "s_drain", "prop_find", "link", "s_num_text", "long"}
    labels = {"old": previous, "new": stops.rankings}
    samples = {n: {label: [] for label in labels} for n in names}
    for repeat in range(3):
        states = {}
        for label in (("old", "new") if repeat % 2 == 0 else ("new", "old")):
            data, times = results(path, names, labels[label])
            states[label] = data
            for n in names:
                samples[n][label].append(times[n])
            for n in ("prop_find", "link"):
                assert n in data.told and any(int(c) >> 24 == LONG for c, *_ in data.got[n]["open"])
        assert set(states["new"].told) <= set(states["old"].told)
        for n in names:
            before, after = (set(map(tuple, states[label].got[n]["open"])) for label in ("old", "new"))
            assert after <= before, (n, repeat, before, after)
    for n, row in samples.items():
        row["median_ratio"] = statistics.median(row["new"]) / statistics.median(row["old"])
    print(json.dumps(samples, indent=2, sort_keys=True))


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--ibex", type=Path)
    args = parser.parse_args()
    assert laser.CBMC, "CBMC is required; missing proofs do not count as success"
    with tempfile.TemporaryDirectory(prefix="laser-proof-trials-") as folder:
        os.environ["LASER_CACHE"] = folder
        progress()
        heaps()
        if args.ibex:
            compare(args.ibex)


if __name__ == "__main__":
    main()
