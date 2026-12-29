"""Checked modular ranks and real Ibex controls: python3 -B r/tests/modular_progress.py [IBEX.lsr]."""
import json
import os
import sys
import tempfile
import time
from pathlib import Path
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import laser
import kept
import remember
import progress
import stops
from names import LONG


def questions(path, old=False, selected=()):
    phases, distances = progress.Progress.guesses_and_phases, progress.Progress.distances
    if old:
        progress.Progress.guesses_and_phases = lambda self, *args, **kw: self.guesses(*args, **kw)
        progress.Progress.distances = lambda *args: []
    try:
        model = stops.Model(path)
        return {d[2]: stops.question(model, d) for d in model.fns("fn", "pub") if not selected or d[2] in selected}
    finally:
        progress.Progress.guesses_and_phases, progress.Progress.distances = phases, distances


def solve(text):
    t = time.monotonic()
    answer = stops.answer(laser.CBMC, text, 5)
    assert isinstance(answer, dict), answer
    return answer, time.monotonic() - t


def exhaustive():
    cases = 0
    for step in (2, 4, 8, 16, 32, 64, 128):
        for start in range(256):
            orbit, p = set(), start
            while p not in orbit:
                orbit.add(p)
                p = (p + step) & 255
            for end in range(256):
                # Concrete execution reaches the sentinel iff it belongs to the visited orbit.
                terminates = end in orbit
                # Independently check the strict rank on every continuing edge allowed by the phase.
                admitted = all(((end - ((p + step) & 255)) & 255) < ((end - p) & 255)
                               for p in range(start % step, 256, step) if p != end and ((p + step) & 255) != end)
                assert admitted == terminates, (step, start, end)
                cases += 1
    print(f"{cases} exhaustive 8-bit start/end/stride cases agree with concrete orbit termination", flush=True)


def cache_boundary(folder):
    tool = Path(folder, "tool")
    tool.mkdir()
    module = tool / "progress.py"
    module.write_text("candidate = 0")
    (tool / "c_names.txt").write_text("")
    with patch.object(kept, "HERE", tool), patch.object(remember, "HERE", tool):
        first = kept.compiler_hash([]), remember.place(laser.CBMC, "question", by=("progress.py",))
        module.write_text("candidate = 1")
        second = kept.compiler_hash([]), remember.place(laser.CBMC, "question", by=("progress.py",))
    assert first[0] != second[0] and first[1] != second[1], (first, second)
    print("a module-only edit invalidates front-end and proof cache identities", flush=True)


def main():
    assert laser.CBMC, "CBMC is required"
    assert "progress.py" in stops.BY
    exhaustive()
    with tempfile.TemporaryDirectory(prefix="laser-modular-") as cache:
        os.environ["LASER_CACHE"] = cache
        cache_boundary(cache)
        path = HERE / "modular_progress.lsr"
        old, new = questions(path, old=True), questions(path)
        good = {"stride32", "stride64", "continuing", "fourteen"}
        for name, text in new.items():
            got, took = solve(text)
            assert bool(got["open"]) == (name not in good), (name, got)
            if name == "loses_phase":
                assert "phase" in text and "% 2ull" in text
                assert any(int(c) >> 24 == LONG for xs in got["open"] for c in xs), got
            if name in good:
                before, _ = solve(old[name])
                assert any(int(c) >> 24 == LONG for xs in before["open"] for c in xs), (name, before)
            print(name, "proved" if name in good else "open as required", round(took, 3), flush=True)
        if len(sys.argv) > 1:
            path = Path(sys.argv[1])
            names = {"call_native", "enter", "enter_via", "prop_find", "link", "until", "s_drain"}
            old, new = questions(path, old=True, selected=names), questions(path, selected=names)
            rows = []
            for name in old:
                before, a = solve(old[name])
                after, b = solve(new[name])
                assert set(map(tuple, after["open"])) <= set(map(tuple, before["open"])), (name, before, after)
                if name == "call_native":
                    assert before["open"] and not after["open"], (before, after)
                if name in {"prop_find", "link"}:
                    assert after["open"], name
                rows.append(dict(name=name, old_seconds=a, new_seconds=b, old=before["open"], new=after["open"]))
                print(json.dumps(rows[-1]), flush=True)
            print(json.dumps(rows, indent=2))


if __name__ == "__main__":
    main()
