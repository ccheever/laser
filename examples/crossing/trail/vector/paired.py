"""Interleave the two executables and compare the same addresses in both."""
# @ref LLP 0049.017.011#replacing-the-reader
from collections import defaultdict
import gzip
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


def schedule():
    for block in range(BLOCKS):
        for i, route in enumerate(ROUTES if block % 2 == 0 else ROUTES[::-1]):
            for j, mode in enumerate(MODES if (block + i) % 2 == 0 else MODES[::-1]):
                first = (block + i + j) % 2
                for visit, position in enumerate((first, 1-first, 1-first, first)):
                    yield [block, route, mode, visit, POSITIONS[position]]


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
            _, route, mode, _, position = key
            program = root / position / route / "joint"
            csv = subprocess.check_output([program, mode], text=True)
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
            run = report.parse(io.StringIO(csv))
            if (mode == "reader") != (run[1] == report.READERS) or "previous" not in run[1]:
                raise ValueError("missing comparison")
            if ("writer" in MODES) != ("matched" in run[1]):
                raise ValueError("wrong Rust control")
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
    if sys.argv[1] in ("vector", "batch"):
        experiment = sys.argv.pop(1)
        if experiment == "batch":
            MODES = ("writer", "paired")
    if len(sys.argv) == 3:
        collect(Path(sys.argv[1]), Path(sys.argv[2]))
    summarize(Path(sys.argv[-1]))
