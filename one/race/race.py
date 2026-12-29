"""Build the eight small programs in several ways and time them against each other, as LLP 0065.002 says.

    python3 -B race.py OUT.csv [--rounds 41] [--only find,count] [NAME ...]     two processes, everything that was measured goes to OUT.csv
    python3 -B race.py OUT.csv --read [--against rust-best] [NAME ...]          the tables again, against another version

NAME is the name of a file here without its ending, or of one with `.rs` as `rust-plain` and `rust-best`. With `+written`
after it, every loop of R stays as it was written. `again` is the version that the others are compared with, a second time,
and shows how much is noise."""
import argparse, csv, random, re, subprocess as sp, sys, tempfile
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor
from math import comb
from pathlib import Path
from statistics import median

HERE = Path(__file__).resolve().parent
LAYOUTS = 4


def run(*args):
    done = sp.run([str(a) for a in args], capture_output=True, text=True)
    if done.returncode:
        sys.exit(f"{' '.join(map(str, args))}\n{done.stderr}{done.stdout}")
    return done.stdout


def build(name, out):
    """The same functions in four orders, so that nobody wins by where the code happens to lie."""
    file, _, how = name.partition("+")
    kind, _, stem = file.rpartition("-")
    libs = [out / f"{name}{i}.dylib" for i in range(LAYOUTS)]
    if kind == "o":
        # `o-pin` and `o-rel`: the objects that the proof read, and those of a plain release build.
        objects = [HERE / f"{n}.{stem}.o" for n in ("find", "count", "blend", "total", "adds", "cells", "lookup", "machine")]
        objects = [o for o in objects if o.exists()]
        link = lambda lib, *more: run("clang", "-shared", *more, "-o", lib, *objects)
        order = "-Wl,-order_file,"
    elif kind == "rust":
        link = lambda lib, *more: run("rustc", "--edition", "2021", "-C", "opt-level=3", "-C", "panic=abort", "-C", "codegen-units=1", "--crate-type", "cdylib", *(["-C", "jump-tables=no"] if how == "nojt" else []), *more, "-o", lib, HERE / f"{stem}.rs")
        order = "-Clink-arg=-Wl,-order_file,"
    elif (HERE / f"forms/{file}.c").exists():
        link = lambda lib, *more: run("clang", "-O3", "-w", "-shared", "-fPIC", *(["-fno-jump-tables"] if "nojt" in file else []), *more, "-o", lib, HERE / f"forms/{file}.c")
        order = "-Wl,-order_file,"
    else:
        source = next(p for p in (HERE / f"{file}.lsrr", HERE / f"forms/{file}.lsrr") if p.exists())
        link = lambda lib, *more: run("env", *(["LASER_TURNS=1"] if how == "written" else []), sys.executable, "-B", HERE.parents[1] / "r/laser.py", "build", source, "-o", lib, "--believe-same", *(["--flags", f"-O3 -fno-stack-protector {more[0]}"] if more else []))
        order = "-Wl,-order_file,"
    link(libs[0])
    names = re.findall(r"^\w+ [tT] (\S+)$", run("nm", libs[0]), re.M)
    for i, lib in enumerate(libs[1:], 1):
        random.Random(f"{name} {i}").shuffle(names)
        lib.with_suffix(".order").write_text("\n".join(names) + "\n")
        link(lib, f"{order}{lib.with_suffix('.order')}")
    return libs


def interval(xs):
    """The median, and two values that it lies between in 95 of 100 cases."""
    xs, k, tail = sorted(xs), 0, 0
    while 40 * (tail + comb(len(xs), k)) <= 2 ** len(xs):
        tail += comb(len(xs), k)
        k += 1
    return median(xs), xs[max(k, 1) - 1], xs[-max(k, 1)]


def tables(rows, against, names):
    times = defaultdict(dict)
    for run_, case, turn, version, _, ns in rows:
        times[case, version][run_, turn] = float(ns)
    cases, versions = list(dict.fromkeys(c for c, _ in times)), list(dict.fromkeys(v for _, v in times))
    versions = [v for v in (names or versions) if v != against and v in versions]
    print(f"{'':14}{against + ' ns':>14}" + "".join(f"{v:>22}" for v in versions))
    for c in cases:
        base = times.get((c, against))
        if not base:
            continue
        line = f"{c:14}{median(base.values()):14.0f}"
        for v in versions:
            mine = times.get((c, v))
            if not mine:
                line += f"{'':22}"
                continue
            both = [interval([mine[k] / base[k] for k in base if k[0] == r]) for r in sorted({r for r, _ in base})]
            low, high = min(x[1] for x in both), max(x[2] for x in both)
            line += f"{median(mine[k] / base[k] for k in base):8.2f} [{low:.2f}, {high:.2f}]".rjust(22)
        print(line)


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("out", type=Path)
    a.add_argument("names", nargs="*")
    a.add_argument("--rounds", type=int, default=41)
    a.add_argument("--only", default="all")
    a.add_argument("--read", action="store_true")
    a.add_argument("--against", default="rust-best")
    a.add_argument("--seed", type=int, default=random.randrange(1 << 30))
    a = a.parse_intermixed_args()
    if not a.read:
        names = a.names or ["rust-best", "rust-plain", "plain", "checked", "best"]
        with tempfile.TemporaryDirectory() as d:
            out = Path(d)
            with ThreadPoolExecutor(4) as pool:
                libs = dict(zip(names, pool.map(lambda n: build(n, out), names)))
            run("clang", "-O2", "-o", out / "race", HERE / "race.c")
            again = [Path(shutil_copy(lib, out)) for lib in libs[a.against if a.against in libs else names[0]]]
            with open(a.out, "w") as f:
                f.write("process,case,round,version,layout,ns\n")
                for p in (1, 2):
                    said = run(out / "race", a.rounds, a.seed + p, a.only, *(f"{n}={','.join(map(str, ls))}" for n, ls in {**libs, "again": again}.items()))
                    f.write("".join(f"{p},{line}\n" for line in said.split("\n") if line))
    rows = list(csv.reader(open(a.out)))[1:]
    present = {r[3] for r in rows}
    tables(rows, a.against if a.against in present else (a.names or [r[3] for r in rows])[0], a.names + ["again"] * bool(a.names))


def shutil_copy(lib, out):
    """The same library under another name, or the system gives back the one that is there."""
    to = out / f"again-{lib.name}"
    to.write_bytes(lib.read_bytes())
    return to


if __name__ == "__main__":
    main()
