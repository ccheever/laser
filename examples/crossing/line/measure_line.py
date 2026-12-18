"""Build the line-index trials, check linked dispatch, collect paired raw timings."""
import argparse
import csv
import hashlib
import json
from pathlib import Path
import random
import re
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "pyramid"))
import linked
import measure

ARMS = ("elm", "rain", "gale", "gold", "repeat", "extra")
NAMES = ["_" + a + "_" + f for a in ARMS[:4] for f in ("fit", "hit")]
ORDERS = ("first", "last")
TRIALS = range(24)
LAYOUTS = [(o, i) for o in ORDERS for i in range(4)]
CC = ["clang", "-O3", "-mcpu=native", "-std=c11", "-Wall", "-Wextra", "-Werror"]
run = measure.run
digest = measure.digest


def check_dispatch(exe, names):
    symbols = run(exe.parent, "llvm-nm", exe)
    tables = re.findall(r"(?m)^([0-9a-f]+) s _arms$", symbols)
    if not tables:
        raise ValueError("missing dispatch table")
    fixups = run(exe.parent, "xcrun", "dyld_info", "-fixups", exe)
    entries = {int(p, 16): int(v, 16) for p, v in re.findall(
        r"__DATA_CONST\s+__const\s+(0x\w+)\s+rebase\s+(0x\w+)", fixups)}
    data = exe.read_bytes()
    base, _, offset = linked.text_section(exe)
    for table in tables:
        address = int(table, 16)
        for i, tag in enumerate(ARMS):
            slot = address + 24*i
            off = offset + entries[slot] - base
            assert 0 < off < len(data) and data[off:].startswith(tag.encode() + b"\0")
            target = "elm" if i >= 4 else tag
            for j, op in enumerate(("fit", "hit"), 1):
                assert entries[slot + 8*j] == names["_" + target + "_" + op]
    return len(tables)


def link_entries(root, objects):
    # Gold has one 32-byte-aligned text atom. Reverse implementations
    # without separating its functions. Shift that atom by 32 and the
    # remaining entries by 16 on each step, in both orders.
    with (root / "positions.csv").open("x") as out:
        print("order,link," + ",".join(NAMES), file=out)
        for order in ORDERS:
            reverse = order == "last"
            group = NAMES[:6]
            names = NAMES[6:] + ["_gap"] + group[4:] + group[2:4] + group[:2] if reverse else (
                group + ["_gap"] + NAMES[6:])
            (root / "order").write_text("_pad\n" + "\n".join(names) + "\n")
            positions = {n: set() for n in NAMES}
            for i in range(4):
                pad, gap = (32+32*i, 64-16*i) if reverse else (4+16*i, 32+16*i)
                (root / "pad.s").write_text(
                    ".text\n.subsections_via_symbols\n" + "".join(
                        f".globl {n}\n.no_dead_strip {n}\n{n}:\n.space {size}\n"
                        for n, size in [("_pad", pad), ("_gap", gap)]))
                exe = order + str(i)
                run(root, "clang", "-Wl,-order_file,order", "-Wl,-dead_strip", "pad.s",
                    "driver.o", "check.o", *objects, "-o", exe)
                found = {n: int(a, 16) for a, kind, n in map(str.split, run(
                    root, "llvm-nm", "-gU", exe).splitlines()) if kind == "T" and n in names}
                assert sorted(found, key=found.get) == names, found
                for n in NAMES:
                    positions[n].add(found[n] % (128 if n.startswith("_gold") else 64))
                print(order, i, *(hex(found[n]) for n in NAMES), sep=",", file=out)
            assert all(len(p) == 4 for p in positions.values()), positions


def build(root, paths):
    root.mkdir()
    sources = ["time.c", "check.c", "api.h", "brief.md", "smoke.c"]
    ids = {s: digest(HERE / s) for s in sources}
    for src, obj in [("time", "driver"), ("check", "check")]:
        run(root, *CC, "-c", HERE / (src + ".c"), "-o", obj + ".o")
    if not paths:
        run(root, *CC, "-c", HERE / "smoke.c", "-o", "smoke.o")
        paths = [root / "smoke.o"]
        measure.LIBS = ["check.o", *paths]
        measure.NAMES = NAMES
        measure.link(root)
    else:
        assert len(paths) == 3
        link_entries(root, paths)
    for i, path in enumerate(paths):
        ids["input" + str(i)] = digest(path)
    with (root / "positions.csv").open() as src, (root / "linked.csv").open("x") as out:
        print("exe,symbol,address,bytes,sha256", file=out)
        for row in csv.DictReader(src):
            exe = root / (row.pop("order") + row.pop("link"))
            names = {key: int(value, 16) for key, value in row.items()}
            tables = check_dispatch(exe, names)
            asm = run(root, "llvm-objdump", "-d", exe)
            (root / (exe.name + ".dis")).write_text(asm)
            linked.inspect(exe, names, out=out)
            log = run(root, exe)
            assert log.splitlines() == [a + " ok" for a in ARMS[:4]]
            ids[exe.name] = digest(exe)
            print(exe.name, "dispatch tables", tables, "passed")
    for path in ["positions.csv", "linked.csv", "driver.o", "check.o"]:
        ids[path] = digest(root / path)
    (root / "build.json").write_text(json.dumps(ids, indent=2) + "\n")


def collect(root, phase):
    ids = json.loads((root / "build.json").read_text())
    for o, p in LAYOUTS:
        assert digest(root / (o + str(p))) == ids[o + str(p)]
    rng = random.Random(167132 if phase == "confirm" else 50119)
    with (root / (phase + ".csv")).open("x") as out:
        print("session,order,link,trial,seed,n,full,pass,arm,reps,ns", file=out)
        for s in range(20):
            for t in rng.sample(list(TRIALS), len(TRIALS)):
                seed = rng.randrange(1, 2**32)
                for o, p in rng.sample(LAYOUTS, len(LAYOUTS)):
                    rows = run(root, root / (o + str(p)), str(t), str(seed)).splitlines()
                    if len(rows) != 72:
                        raise ValueError((s, o, p, t, len(rows)))
                    for row in rows:
                        print(s, o, p, t, seed, row, sep=",", file=out)
            out.flush()
            print(phase, s + 1, flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("action", choices=("build", "calibrate", "confirm"))
    parser.add_argument("inputs", type=Path, nargs="*")
    args = parser.parse_args()
    if not __debug__:
        parser.error("run with assertions enabled")
    if args.action == "build":
        build(args.root.resolve(), [p.resolve() for p in args.inputs])
    else:
        collect(args.root.resolve(), args.action)
