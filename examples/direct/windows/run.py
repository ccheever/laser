"""Rebuild the static comparison from the repository root. Requires Arm64
assembly support in clang and llvm-objcopy. No candidate words are run.
"""
# @ref LLP 0047.010.000#decision-before-testing — replay paths against source.
import contextlib
import hashlib
import os
from pathlib import Path
import runpy
import subprocess
import sys
import tempfile

import oracle

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CARGO = ["cargo", "test", "--offline", "--release", "-p", "laser-pilot", "--lib"]
FROZEN = "029beb6c81159e5931b6ebdd2d312ba760f0831b069d6eb0b06054d8e46d3915"


TRANSFER = "9e2ba81bae74e8f8c8bf80371091ef56179d3cbd7e018c81f154b5e8404f0d57"


def solver(work):
    source = work / "late.lsrm"
    code = work / "late.bin"
    with source.open("wb") as out:
        subprocess.run([sys.executable, "-B", ROOT/"examples/ibex3/bytecode/adjacent.py",
                        "--late-load"], stdout=out, check=True)
    text = source.read_text()
    (work/"late.s").write_text(text[text.index("  start:"):])
    subprocess.run(["clang", "-target", "arm64-apple-darwin", "-c", "late.s",
                    "-o", "late.o"], cwd=work, check=True)
    subprocess.run(["llvm-objcopy", "--dump-section", "__TEXT,__text=late.bin",
                    "late.o"], cwd=work, check=True)
    oracle.solver(source, code)
    oracle.diamonds(0)
    oracle.diamonds(1)


def trace(path, edges, debit, init):
    assert path and path[0] == 0
    paid = False
    for j, pc in enumerate(path):
        if pc == init and not paid:
            assert j == len(path)-1
            return
        if pc == init or pc == debit:
            paid = pc == debit
        assert j+1 < len(path) and path[j+1] in edges[pc]
    raise AssertionError("missing failure")


def compare(work, forward):
    # Keep the answer generator unchanged. Observe each source graph
    # at verdict time, before moving to the next retargeting.
    graphs = []
    original = oracle.verdict

    def capture(ops, jumps, debit, init):
        edges = [[] for _ in ops]
        for pc, op in enumerate(ops):
            if pc in jumps:
                edges[pc].append(jumps[pc])
            if op not in ("ret", "b"):
                edges[pc].append(pc+1)
        graphs.append((edges, debit, init))
        return original(ops, jumps, debit, init)

    cases, paths = work/"full", work/"paths"
    oracle.verdict = capture
    try:
        with cases.open("w") as out, contextlib.redirect_stdout(out):
            if forward:
                runpy.run_path(str(HERE/"forward.py"), run_name="__main__")
            else:
                solver(work)
    finally:
        oracle.verdict = original
    assert hashlib.sha256(cases.read_bytes()).hexdigest() == (TRANSFER if forward else FROZEN)
    rows = cases.read_text().splitlines()
    assert len(rows) == len(graphs) > 0
    expected = {}
    unique = set()
    dead = 0
    for line, graph in zip(rows, graphs):
        name, verdict, words = line.split(" ", 2)
        unique.add(words)
        edges, debit, init = graph
        seen, queue = set(), [0]
        while queue:
            pc = queue.pop()
            if pc not in seen:
                seen.add(pc)
                queue.extend(edges[pc])
        dead += init not in seen
        if verdict == "reject":
            for checker in ("control", "independent"):
                assert (checker, name) not in expected
                expected[checker, name] = graph
    inputs, answers = work/"input", work/"answers"
    with inputs.open("w") as source, answers.open("w") as key:
        for line in rows:
            name, verdict, words = line.split(" ", 2)
            print(words, file=source)
            print(name, verdict, file=key)
    env = dict(os.environ, LASER_WINDOW_CASES=str(inputs), LASER_WINDOW_PATHS=str(paths),
               LASER_WINDOW_ANSWERS=str(answers))
    env.pop("LASER_FORWARD", None)
    if forward:
        env["LASER_FORWARD"] = "1"
    subprocess.run(CARGO + ["window_corpus", "--", "--ignored", "--nocapture"],
                   env=env, cwd=ROOT, check=True)
    count = len(expected)
    for line in paths.read_text().splitlines():
        checker, name, *pcs = line.split()
        trace(list(map(int, pcs)), *expected.pop((checker, name)))
    assert not expected
    print(f"{len(rows)} rows, {len(unique)} distinct inputs, {dead} unreachable loads, "
          f"{count} paths checked", flush=True)
    if not forward and "--time" in sys.argv:
        subprocess.run(CARGO + ["window_cost", "--", "--ignored", "--nocapture"],
                       env=env, cwd=ROOT, check=True)


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("run with Python assertions enabled")
    with tempfile.TemporaryDirectory() as tmp:
        compare(Path(tmp), False)
        compare(Path(tmp), True)
