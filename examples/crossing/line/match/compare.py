"""Diagnostic oracle for two exact public entry images in the disclosed replay."""
import csv
import io
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent.parent / "pyramid"))
import linked

SYMBOLS = ("_gold_fit", "_gold_hit")


def targets():
    with (HERE.parent / "mainrun/linked.csv").open() as src:
        rows = list(csv.DictReader(src))
    result = {}
    for symbol in SYMBOLS:
        group = [r for r in rows if r["symbol"] == symbol]
        assert len({r["exe"] for r in group}) == len(group) == 8
        assert all(int(r["address"], 16) % 32 == 0 for r in group)
        unique = {(int(r["bytes"]), r["sha256"]) for r in group}
        assert len(unique) == 1
        result[symbol] = unique.pop()
    return result


def compare(image, expected):
    names = {}
    for line in subprocess.check_output(["llvm-nm", "-gU", image], text=True).splitlines():
        addr, kind, name = line.split()
        if name in SYMBOLS:
            assert kind == "T" and name not in names
            names[name] = int(addr, 16)
    if set(names) != set(SYMBOLS):
        raise ValueError(f"expected both {SYMBOLS} in {image}")
    stream = io.StringIO()
    linked.inspect(image, names.copy(), out=stream)
    passed = set()
    for _, name, addr, size, digest in csv.reader(stream.getvalue().splitlines()):
        aligned = int(addr, 16) % 32 == 0
        if aligned and expected[name] == (int(size), digest):
            passed.add(name)
        print(image.name, name, addr, size, digest,
              "match" if name in passed else "different", "aligned" if aligned else "unaligned")
    return passed == set(SYMBOLS)


if __name__ == "__main__":
    if not __debug__ or len(sys.argv) < 2:
        raise SystemExit("supply linked Darwin arm64 images and enable assertions")
    locked = targets()
    results = [compare(Path(path), locked) for path in sys.argv[1:]]
    sys.exit(0 if all(results) else 1)
