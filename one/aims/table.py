"""What does an abstraction cost? Builds pairs.lsr, loops.lsr and free.lsr, where `NAME_w` works on plain numbers and `NAME_k` or `NAME_s` does the same with a type of its own, and counts
the instructions of each function, those with vectors, and what reads or writes memory. usage: python3 -B table.py [FOLDER WITH A COMPILER]"""
import re
import subprocess as sp
import sys
import tempfile
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
TOOL = Path(sys.argv[1] if len(sys.argv) > 1 else HERE.parents[1] / "r") / "laser.py"


def counted(library):
    n, name = {}, None
    for x in sp.run(["otool", "-tv", library], capture_output=True, text=True, check=True).stdout.splitlines():
        if x[:1] == "_":
            name = re.sub(r"^_(f_)?|\.cold\.\d+|:$", "", x)
        elif name and "\t" in x:
            c = n.setdefault(name, Counter())
            c["all"] += 1
            c["vectors"] += bool(re.search(r"\.(4s|16b|2d|8h|8b|2s)", x))
            c["memory"] += bool(re.search(r"\t(ld|st)", x))
    return n


def main():
    print("| Pair | Instructions | With vectors | Reads and writes | |\n|---|---:|---:|---:|---|")
    with tempfile.TemporaryDirectory() as d:
        for file in ("pairs", "loops", "free"):
            sp.run([sys.executable, "-B", TOOL, "build", HERE / f"{file}.lsr", "-o", f"{d}/{file}.dylib"], check=True, env={"PATH": "/usr/bin:/bin", "HOME": str(Path.home()), "LASER_CACHE": f"{d}/cache"})
            n = counted(f"{d}/{file}.dylib")
            for w in sorted(x for x in n if x.endswith("_w")):
                k = next((w[:-1] + e for e in "ks" if w[:-1] + e in n), None)
                if k:
                    a, b = n[w], n[k]
                    same = b["vectors"] >= a["vectors"] * 0.8 and b["memory"] <= a["memory"] and b["all"] <= a["all"] + 2
                    print(f"| {w[:-2]} | {a['all']} → {b['all']} | {a['vectors']} → {b['vectors']} | {a['memory']} → {b['memory']} | {'free' if same else '**costs**'} |")


main()
