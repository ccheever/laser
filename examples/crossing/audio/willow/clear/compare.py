"""Replay a Willow clear comparison on Darwin Arm64. Pass the laser binary.
@ref LLP 0049.019.004#carry-a-nested-edit-to-paired-stores
"""
import csv
import json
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


def compare():
    spec = willow / "history.lsrk"
    query = [laser, "query", "entry", spec, here / "clear.lsrm"]
    image = json.loads(run(*query, "--json"))
    assert image["selectable"] is False and len(image["words"]) == 19
    # Transport exactly the inspector's words into an experimental object.
    # Recheck the linked interval in every executable before running it.
    (work / "tile.S").write_text(".text\n.p2align 5\n.globl _tile_clear\n_tile_clear:\n" +
                                 "".join(f".long {w}\n" for w in image["words"]))
    run("clang", "-c", "tile.S")
    run(laser, "build", spec, "--release", "--symbol-prefix", "willow_",
        "--emit-abi", "native", "--static-lib", "native/lib.a")
    for name in ("history", "local"):
        run("rustc", "--edition=2024", "--crate-type=lib", "--emit=obj", "-Copt-level=3",
            "-Ctarget-cpu=native", "-Cpanic=abort", rust / (name + ".rs"), "-o", name + ".o")
    expected = run(*query, "--proof-input", "--with-source")

    def exercise(source, *flags):
        run("clang", "-O3", "-mcpu=native", "-Inative", *flags, source, "tile.o",
            "history.o", "local.o", "native/lib.a", "-o", "measure")
        actual = run(*query, "--proof-input", "--with-source", "--symbol-prefix", "tile_",
                     "--require-linked-entries", "measure")
        if actual != expected:
            raise ValueError("linked proof input changed")
        return run("./measure")

    for name in ("tile", "willow", "natural", "tuned", "local"):
        report = exercise(willow / "test.c", "-Dwillow_clear=" + name + "_clear")
        assert report.startswith("OK.")
    return exercise(here / "compare.c", "-Wall", "-Wextra", "-Werror")


def summarize(lines):
    groups = {}
    for row in csv.DictReader(lines):
        groups.setdefault((row["offset"], row["integrated"], row["words"]), []).append(row)
    assert len(groups) == 16
    for key, rows in groups.items():
        assert len(rows) == 30
        s = " ".join(key) + " %.2f" % statistics.median(float(r["tile"]) for r in rows)
        for other in ("willow", "natural", "tuned", "local"):
            d = sorted(100*(float(r["tile"])/float(r[other])-1) for r in rows)
            s += "  %+.1f [%+.1f,%+.1f]" % (statistics.median(d), d[9], d[20])
        print(s)


if __name__ == "__main__":
    laser = Path(sys.argv[1]).resolve()
    with tempfile.TemporaryDirectory() as scratch:
        work = Path(scratch)
        data = compare()
    with Path(sys.argv[2]).open("x") as out:
        out.write(data)
    summarize(data.splitlines())
