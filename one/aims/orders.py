"""Does one version of the compiler make faster programs than another, wherever their functions lie? The place of a function alone moves a time by some percent, so one library against another tells
little, however often they race. Here both are linked in many random orders of their functions, and each order is one trial.

orders.py write FOLDER FILE.lsr ORDERS OLD NEW    builds FILE with OLD/laser.py and NEW/laser.py, and links each in so many orders
orders.py race FOLDER ROUNDS                      times the workloads of ../market/speed.py, all libraries in turn. It needs check.py, model.py and speed.py in PYTHONPATH, and no compiler
orders.py say FOLDER                              new against old, with an interval over the orders. As a control the first half of the orders of `old` against the other half"""
import math
import random
import re
import statistics as st
import subprocess as sp
import sys
import time
from pathlib import Path

WAYS = "old", "new"


def names(library):
    """All functions in a file, by where they lie."""
    return [x.split()[2] for x in sp.run(["nm", "-n", library], check=True, capture_output=True, text=True).stdout.splitlines() if re.match(r"\w+ [tT] ", x)]


def linked(o, seeds):
    """This object as libraries `NAME.SEED.dylib`, the functions in another order in each. It is an error if they aren't."""
    seen = set()
    for k in seeds:
        order, out = sorted({x for x in names(o) if not x.startswith("ltmp")}), o.with_suffix(f".{k}.dylib")
        random.Random(k).shuffle(order)
        o.with_suffix(".order").write_text("\n".join(order) + "\n")
        sp.run(["clang", "-O3", "-shared", f"-Wl,-order_file,{o.with_suffix('.order')}", "-o", out, o], check=True)      # with -O3 the linker merges equal functions, as in a build
        seen.add(tuple(names(out)))
    assert len(seen) == len(seeds), f"{o}: {len(seen)} orders and not {len(seeds)}"


def write(d, file, orders, *compilers):
    d.mkdir(parents=True, exist_ok=True)
    for way, laser in zip(WAYS, compilers):
        sp.run([sys.executable, "-B", Path(laser, "laser.py"), "build", file, "--parts", "-o", d / f"{way}.o"], check=True)
        linked(d / f"{way}.o", range(int(orders)))


def race(d, rounds):
    from check import load
    from speed import texts
    runs, r = {tuple(x.name.split(".")[:2]): load(str(x)) for x in sorted(d.glob("*.*.dylib"))}, random.Random(1)
    with open(d / "times.txt", "w") as out:
        for name, text in texts().items():
            for n in range(int(rounds)):
                answers = set()
                for x in r.sample(list(runs), len(runs)):
                    a = time.process_time()
                    got = runs[x](text, 1 << 27)
                    out.write(f"{name.replace(' ', '-')} {n} {x[0]} {x[1]} {time.process_time() - a:.6f}\n")
                    answers.add(hash(got))
                assert len(answers) == 1, "they do not agree"


def say(d):
    times, r = {}, random.Random(1)
    for x in (d if d.is_file() else d / "times.txt").read_text().splitlines():
        name, _, way, k, t = x.split()
        times.setdefault((name, way, int(k)), []).append(float(t))
    kinds, orders = list(dict.fromkeys(k for k, _, _ in times)), sorted({k for _, _, k in times})
    print(f"{len(orders)} orders of each, {len(next(iter(times.values())))} rounds\n\n| | new against old | the control | from one order to another |\n|---|---:|---:|---:|")
    def told(a, b):
        mean = lambda a, b: 100 * (math.exp(st.fmean(a) - st.fmean(b)) - 1)
        all_ = sorted(mean(r.choices(a, k=len(a)), r.choices(b, k=len(b))) for _ in range(4000))
        return f"{mean(a, b):+.1f} % ({all_[100]:+.1f} to {all_[3899]:+.1f})"
    for name, some in [(x, [x]) for x in kinds] + [("all", kinds)]:
        a, b = ([st.fmean(math.log(st.median(times[k, way, o])) for k in some) for o in orders] for way in ("new", "old"))
        print(f"| {name} | {told(a, b)} | {told(b[:len(b) // 2], b[len(b) // 2:])} | ±{100 * st.stdev(b):.1f} % |")


if __name__ == "__main__":
    {"write": write, "race": race, "say": say}[sys.argv[1]](Path(sys.argv[2]).resolve(), *sys.argv[3:])
