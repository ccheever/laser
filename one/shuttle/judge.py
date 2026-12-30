"""What the judge of the second trial runs himself.

judge.py right TASK LIBRARY [SEED]             the hidden model against a hand-in, 6,000 scripts
judge.py race TASK ROUNDS NAME=LIBRARY ...     all of them in turns against the reference in C, each round in another order, and the median of each
judge.py cost TABLE A B                        what side A pays until it is done, as a share of B, and where that lies in 90 of 100 cases. TABLE has a line for each author: name,side,dollars,done"""
import csv
import random
import re
import shutil
import statistics
import subprocess as sp
import sys
import tempfile
from pathlib import Path


def right(task, lib, seed="1"):
    with tempfile.TemporaryDirectory() as tmp:                # beside copies that no author can have touched
        for x in "check.py", "model.py":
            shutil.copy(Path(task) / x, tmp)
        shutil.copy(lib, Path(tmp) / "judged.dylib")
        return sp.run(["/usr/bin/python3", "check.py", "./judged.dylib", "6000", seed, "--cover"], cwd=tmp).returncode


def race(task, rounds, *who):
    who, got = dict(x.split("=", 1) for x in who), {}
    with tempfile.TemporaryDirectory() as tmp:
        for x in "speed.py", "reference.c":
            shutil.copy(Path(task) / x, tmp)
        who["reference"] = "reference.c"                      # against itself: how much is noise
        for name, lib in who.items():
            to = Path(tmp) / f"{name}.dylib"
            if name == "reference":
                sp.run(["clang", "-O3", "-mcpu=native", "-dynamiclib", "reference.c", "-o", to], cwd=tmp, check=True)
            else:
                shutil.copy(lib, to)
        for _ in range(int(rounds)):
            for name in random.sample(sorted(who), len(who)):
                said = sp.run(["/usr/bin/python3", "speed.py", f"{name}.dylib"], cwd=tmp, capture_output=True, text=True).stdout
                for load, share in re.findall(r"(?m)^(bulk|mixed) .* ([\d.]+)%", said):
                    got.setdefault((name, load), []).append(float(share))
    print("name,load,median,lowest,highest,rounds")
    for (name, load), xs in sorted(got.items()):
        print(f"{name},{load},{statistics.median(xs):.1f},{min(xs):.1f},{max(xs):.1f},{len(xs)}", flush=True)


def cost(table, a, b, draws=10000):
    rows = list(csv.DictReader(open(table)))
    side = {s: [(float(r["dollars"]), int(r["done"])) for r in rows if r["side"] == s] for s in (a, b)}

    def until_done(xs):
        return sum(d for d, _ in xs) / n if (n := sum(k for _, k in xs)) else float("inf")

    r = random.Random(1)
    many = []
    for _ in range(draws):
        x, y = (until_done(r.choices(side[s], k=len(side[s]))) for s in (a, b))
        many.append(1.0 if x == y else x / y if y != float("inf") else 0.0)
    many.sort()
    x, y = until_done(side[a]), until_done(side[b])
    print(f"{a} ${x:.2f} and {b} ${y:.2f} until done: {x / y:.2f}, in 90 of 100 cases {many[draws // 20]:.2f} to {many[-draws // 20]:.2f}")


if __name__ == "__main__":
    sys.exit({"right": right, "race": race, "cost": cost}[sys.argv[1]](*sys.argv[2:]))
