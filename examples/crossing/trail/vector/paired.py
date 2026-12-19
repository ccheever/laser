"""Interleave the two executables and compare the same addresses in both."""
# @ref LLP 0049.017.011#replacing-the-reader
from collections import defaultdict
from functools import lru_cache
import gzip
import os
import io
import json
import random
import statistics
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "wrap"))
import report

BLOCKS = 12
ROUTES = ("x6", "x7")
POSITIONS = ("front", "back")
# @ref LLP 0049.017.011#replacing-the-writer
MODES = ("reader", "paired")
experiment = "vector"
WIDE = False
STEP = False


def schedule():
    for block in range(BLOCKS):
        for i, route in enumerate(ROUTES if block % 2 == 0 else ROUTES[::-1]):
            if experiment == "reopen":
                # Balance all four mode slots per route and ordered mode
                # neighbors. Cross which placement leads with route order.
                modes = [MODES[(k+block+2*i) % 4] for k in (0,1,3,2)]
            else:
                modes = MODES if (block + i) % 2 == 0 else MODES[::-1]
            for j, mode in enumerate(modes):
                if experiment == "reopen":
                    first = (block//2 + block//4 + ROUTES.index(route) + MODES.index(mode)) % 2
                else:
                    first = (block + i + j) % 2
                for visit, position in enumerate((first, 1-first, 1-first, first)):
                    yield [block, route, mode, visit, POSITIONS[position]]


# @ref LLP 0049.017.011#carrying-state-through-blocks
@lru_cache(maxsize=1)
def orders():
    # Both halves of a crossover pair see the same order. Each task,
    # including its offsets, sees every arm in each slot three times.
    rng = random.Random(20261219)
    rows = [[] for _ in range(2*BLOCKS)]
    # Williams design. Each nonzero difference mod 8 occurs once
    # between neighbors. Shifting the labels gives every ordered pair.
    pattern = (0, 1, 7, 2, 6, 3, 5, 4)
    for start in range(0, len(rows), 8):
        for _ in range(24*12):
            arms = rng.sample("01234567", 8)
            for i, shift in enumerate(rng.sample(range(8), 8)):
                rows[start+i].append("".join(arms[(x+shift) % 8] for x in pattern))
    return ["".join(row) for row in rows]


def verify_order(csv, index):
    lines = csv.splitlines()
    if len(lines) != 289 or not lines[0].endswith(",order"):
        raise ValueError("missing arm order")
    result = [lines[0].rsplit(",", 1)[0]]
    for line in lines[1:]:
        row, order = line.rsplit(",", 1)
        turn, size, family, *_ = map(int, row.split(","))
        i = (12*turn + 4*(17, 257, 4096).index(size) + family)*8
        if order != orders()[index][i:i+8]:
            raise ValueError("wrong arm order")
        result.append(row)
    return "\n".join(result)


def collect(root, dest):
    from blake3 import blake3

    def identity(folder):
        digest = blake3((folder / "joint").read_bytes()).hexdigest()
        if digest != json.loads((folder / "linked.json").read_bytes())["image_blake3"]:
            raise ValueError("changed executable")
        return digest

    images = {(r, p): identity(root / p / r) for r in ROUTES for p in POSITIONS}
    with gzip.open(dest, "xt") as out:
        for key in schedule():
            block, route, mode, visit, position = key
            program = root / position / route / "joint"
            env = os.environ.copy()
            if WIDE:
                env["TRAIL_ORDER"] = orders()[2*block + visit//2]
            # @ref LLP 0049.017.011#restoring-room-after-a-pop
            env.pop("TRAIL_RECOVERY", None)
            if mode.startswith("tight-"):
                env["TRAIL_RECOVERY"] = "1"
            csv = subprocess.check_output([program, mode.split("-")[-1]], text=True, env=env)
            print(json.dumps([key, images[route, position], csv]), file=out)
    for (route, position), digest in images.items():
        if identity(root / position / route) != digest:
            raise ValueError("image identity changed")


def load_data(src):
    table, images = {}, {}
    with gzip.open(src, "rt") as data:
        for expected in schedule():
            key, digest, csv = json.loads(next(data))
            block, route, mode, visit, pos = key
            if key != expected or images.setdefault((route, pos), digest) != digest:
                raise ValueError("unexpected order or image identity")
            tight = mode.startswith("tight-")
            if tight != csv.startswith("tight_round,"):
                raise ValueError("wrong workload family")
            if tight:
                csv = csv[len("tight_"):]
            if WIDE:
                csv = verify_order(csv, 2*block + visit//2)
            run = report.parse(io.StringIO(csv))
            if (mode == "reader") != (run[1] == report.READERS) or "previous" not in run[1]:
                raise ValueError("missing comparison")
            control = {"step": "step", "reopen": "renew"}.get(experiment, "matched")
            if (mode != "reader" and experiment != "vector") != (control in run[1]):
                raise ValueError("wrong Rust control")
            if WIDE != ("retained" in run[1]):
                raise ValueError("wrong writer width")
            table[route, mode, block, visit // 2, pos] = run
        if next(data, None) is not None or len(set(images.values())) != 4:
            raise ValueError("unexpected run count or duplicate images")
    for (r, p), digest in sorted(images.items()):
        print(r, p, digest)
    return table


def summarize(src):
    data = load_data(src)
    samples = random.Random(811)
    indices = [samples.choices(range(BLOCKS), k=BLOCKS) for _ in range(4000)]
    med = statistics.median
    for route in ROUTES:
        for mode in MODES:
            layout, arms, rounds, families = data[route, mode, 0, 0, "front"]
            if mode.startswith("tight-"):
                families = ("refill", "retrace", "walk", "cycle")
            print(route, mode, "median ns, then linked/control [95%] at same address, then within image")
            print("position size family linked previous_same ratio_same", *arms[1:])
            for pos, opposite in (POSITIONS, POSITIONS[::-1]):
                for cell in layout:
                    values = defaultdict(list)
                    for block in range(BLOCKS):
                        pairs = defaultdict(list)
                        for turn in range(2):
                            a = data[route, mode, block, turn, pos][0][cell]
                            b = data[route, mode, block, turn, opposite][0][cell]
                            # Match on input, offset, size, family and repetition count.
                            # Pair successive front/back launches in both orders.
                            for r in range(rounds):
                                linked, previous = a[r][0], b[r][arms.index("previous")]
                                pairs["time"].append(linked)
                                pairs["prev"].append(previous)
                                pairs["same"].append(linked / previous)
                                for j, arm in enumerate(arms[1:], 1):
                                    pairs[arm].append(linked / a[r][j])
                        for key, xs in pairs.items():
                            values[key].append(med(xs))
                    n, family = cell
                    print(pos, n, families[family], f"{med(values['time']):.2f}",
                          f"{med(values['prev']):.2f}",
                          *(report.ratio(values[k], indices) for k in ("same", *arms[1:])))


if __name__ == "__main__":
    if sys.argv[1] in ("vector", "batch", "early", "wide", "step", "reopen"):
        experiment = sys.argv.pop(1)
        WIDE = experiment in ("wide", "step", "reopen")
        STEP = experiment == "step"
        if experiment == "reopen":
            MODES = ("writer", "paired", "tight-writer", "tight-paired")
        elif experiment in ("batch", "wide", "step"):
            MODES = ("writer", "paired")
    if len(sys.argv) == 3:
        collect(Path(sys.argv[1]), Path(sys.argv[2]))
    summarize(Path(sys.argv[-1]))
