"""Instructions in the place of a block against C with intrinsics. python3 -B race.py FOLDER [CHECKS ROUNDS]. Raw times go to FOLDER/race.csv. LLP 0068.010.

Where a loop lands in memory can change its time by half, because of how branches are predicted. So each side is linked eight times with its functions in another order, and what counts is the
middle over all of these. That of the C in four of its layouts against the other four is the noise."""
import random
import re
import subprocess as sp
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
R = HERE.parent.parent / "r"
FLAGS = "-w -O3 -fPIC -ffp-contract=off".split()
FORMS, LAYOUTS = 3, 8


def middle(v):
    s = sorted(v)
    return (s[(len(s) - 1) // 2] + s[len(s) // 2]) / 2


def linked(o, to, name):
    """The same code in several orders."""
    names = re.findall(r" [tT] (_\w+)$", sp.run(["nm", o], capture_output=True, text=True).stdout, re.M)
    for i in range(LAYOUTS):
        order, lib = to / "order", to / f"{name}{i}.dylib"
        order.write_text("\n".join(random.sample(names, len(names))))
        sp.run(["clang", "-shared", "-o", lib, o, f"-Wl,-order_file,{order}"], check=True)
        yield lib


if __name__ == "__main__":
    to = Path(sys.argv[1]).resolve()
    to.mkdir(parents=True, exist_ok=True)
    checks, rounds = (sys.argv[2:] + ["2000", "61"][len(sys.argv) - 2:])[:2]
    random.seed(1)
    sp.run([sys.executable, "-B", R / "laser.py", "build", R / "tests/instructions.lsr", "-o", to / "s.c"], check=True)
    sp.run(["clang", *FLAGS, "-mllvm", "-vectorize-slp=false", "-fno-builtin-memset", "-DNO_SLP", "-fno-strict-aliasing", "-fno-stack-protector", "-I", R, "-c", "-o", to / "s.o", to / "s.c"], check=True)
    libs = [*linked(to / "s.o", to, "s")]
    for form in range(FORMS):
        sp.run(["clang", *FLAGS, f"-DFORM={form}", "-c", "-o", to / "c.o", HERE / "kernels.c"], check=True)
        libs += linked(to / "c.o", to, f"c{form}")
    sp.run(["clang", "-w", "-O2", "-fno-strict-aliasing", "-o", to / "race", HERE / "race.c"], check=True)
    done = sp.run([to / "race", checks, rounds, *libs], stdout=sp.PIPE, text=True)
    if done.returncode:
        sys.exit(1)
    (to / "race.csv").write_text(done.stdout)
    rows = {}
    for line in done.stdout.splitlines():
        k, size, _, *t = line.split(",")
        rows.setdefault((k, size), []).append([float(x) for x in t])
    print("| program | input | S / best C (each layout of S) | C against C | ns for the C | the other forms of C |\n| --- | --- | --- | --- | --- | --- |")
    for (k, size), v in rows.items():
        each = [middle(c) for c in zip(*v)]                 # over the rounds, for each library
        s, forms = each[:LAYOUTS], [each[LAYOUTS * (1 + f):LAYOUTS * (2 + f)] for f in range(FORMS)]
        all_ = [middle(f) for f in forms]
        best = all_.index(min(all_))
        c = all_[best]
        others = ", ".join(f"{f}: {m / c:.2f}" for f, m in enumerate(all_) if f != best)
        print(f"| {k} | {size} | {middle(s) / c:.3f} ({min(s) / c:.3f}-{max(s) / c:.3f}) | {middle(forms[best][:4]) / middle(forms[best][4:]):.3f} ({min(forms[best]) / c:.3f}-{max(forms[best]) / c:.3f}) | {c:,.0f} (form {best}) | {others} |")
