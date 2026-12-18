"""Replay a Willow clear comparison on Darwin Arm64. Pass the laser binary.
@ref LLP 0049.019.004#carry-a-nested-edit-to-paired-stores
@ref LLP 0049.019.004#carry-a-proof-across-schedules
"""
import csv
import json
import random
import statistics
import subprocess
import sys
import tempfile
from pathlib import Path

here = Path(__file__).resolve().parent
willow = here.parent
rust = willow.parent / "rust"


def run(*args):
    return subprocess.check_output(args, cwd=work, text=True)


def checked_inputs(tile, route, values):
    # The Lean test checks these same words, portable body and declared frame.
    def words(text):
        [line] = [s for s in text.splitlines() if s.startswith("def words ")]
        return line+"\n"
    def source(text):
        return text[text.index("def primary : Definition"):]
    joined = source(route) + words(tile) + words(route)
    if source(tile) != source(route) or joined != (here/"route/inputs.txt").read_text():
        raise ValueError("measured images differ from the Willow route proof inputs")
    if source(values) + words(values) != (here/"values/input.txt").read_text():
        raise ValueError("measured image differs from the register allocation proof inputs")


def compare():
    spec = willow / "history.lsrk"
    sources = {"tile": here / "clear.lsrm"}
    for name in ("split", "ahead", "single"):
        sources[name] = here / "paths" / (name + ".lsrm")
    sources["route"] = here / "route" / "trial.lsrm"
    sources["values"] = here / "values" / "trial.lsrm"
    queries = {}
    for name, body in sources.items():
        query = [laser, "query", "entry", spec, body, "--symbol-prefix", name + "_"]
        image = json.loads(run(*query, "--json"))
        if image["selectable"] or image["symbol"] != f"_{name}_clear":
            raise ValueError("unexpected entry")
        # Transport the exact inspector words into a temporary object.
        assembly = (".text\n.p2align 5\n" + f".globl _{name}_clear\n_{name}_clear:\n" +
                    "".join(f".long {w}\n" for w in image["words"]))
        (work / (name + ".S")).write_text(assembly)
        run("clang", "-c", name + ".S")
        query.extend(["--proof-input", "--with-source"])
        queries[name] = query, run(*query)
    checked_inputs(queries["tile"][1], queries["route"][1], queries["values"][1])
    run(laser, "build", spec, "--release", "--symbol-prefix", "willow_",
        "--emit-abi", "native", "--static-lib", "native/lib.a")
    for name in ("history", "local"):
        run("rustc", "--edition=2024", "--crate-type=lib", "--emit=obj", "-Copt-level=3",
            "-Ctarget-cpu=native", "-Cpanic=abort", rust / (name + ".rs"), "-o", name + ".o")

    def exercise(source, *flags, args=()):
        run("clang", "-O3", "-mcpu=native", "-Inative", *flags, source,
            *(name + ".o" for name in sources), "history.o", "local.o", "native/lib.a",
            "-o", "measure")
        for name, (query, expected) in queries.items():
            actual = run(*query, "--require-linked-entries", "measure")
            if actual != expected:
                raise ValueError(f"linked proof input changed for {name}")
        return run("./measure", *args)

    for name in (*sources, "willow", "natural", "tuned", "local"):
        report = exercise(willow / "test.c", "-Dwillow_clear=" + name + "_clear")
        assert report.startswith("OK.")
    return exercise(here / "compare.c", "-Wall", "-Wextra", "-Werror", args=sys.argv[3:])


def summarize(lines, subject="tile"):
    groups = {}
    for row in csv.DictReader(lines):
        groups.setdefault((row["offset"], row["integrated"], row["words"]), []).append(row)
    assert len(groups) == 16
    rng = random.Random(179)
    for key, rows in groups.items():
        current = "values" in rows[0]
        if current:
            if sorted(int(r["round"]) for r in rows) != list(range(10, 50)):
                raise ValueError(f"incomplete paired rounds in {key}")
            for r in rows:
                if int(r["first"]) != int(r["round"]) % 10:
                    raise ValueError(f"wrong first arm in {key}")
        else:
            assert len(rows) in (30, 32, 36)
        s = " ".join(key) + " %.2f" % statistics.median(float(r[subject]) for r in rows)
        for other in rows[0]:
            if other in (subject, "offset", "integrated", "words", "round", "first"):
                continue
            d = sorted(100*(float(r[subject])/float(r[other])-1) for r in rows)
            if current:
                medians = sorted(statistics.median(rng.choices(d, k=40)) for _ in range(5000))
                lo, hi = medians[125], medians[4874]
            else:
                lo, hi = d[9], d[-10]
            s += "  %+.1f [%+.1f,%+.1f]" % (statistics.median(d), lo, hi)
        print(s)


if __name__ == "__main__":
    laser = Path(sys.argv[1]).resolve()
    with tempfile.TemporaryDirectory() as scratch:
        work = Path(scratch)
        data = compare()
    with Path(sys.argv[2]).open("x") as out:
        out.write(data)
    summarize(data.splitlines(), "values")
