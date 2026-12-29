"""What sharing values costs, three times in Ibex and three times in Node, judged by the rule and the limits of LLP 0068.012.

    python3 -B one/js/share/share.py            builds, measures, writes ibex-1.csv to node-3.csv and share.txt
    python3 -B one/js/share/share.py --judge    only reads the CSV files again

The rule: thread CPU time, 41 rounds, each way once in every round and another one first each time. For each round there is the ratio of two ways,
and what counts is the median of these with the interval from the 14th to the 28th, which holds the true median in 97 of 100 cases. A limit is met if
no interval of three runs ends above it, and missed if one begins above it. A second copy of the library runs beside the first, and says how far off
two things are that are the same."""
import csv
import os
import shutil
import subprocess as sp
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
BRIDGE, R = HERE.parent / "bridge", HERE.parents[2] / "r"
sys.path.insert(0, str(R))
COPY = "the second copy of Laser"
LIMITS = [
    ("ibex", "a million floats changed in place", "C", 1.02),
    ("node", "a million floats changed in place", "WebAssembly by hand", 1.10),
    ("ibex", "total of 1000 rows in columns", "C", 1.10),
    ("node", "total of 1000 rows in columns", "JavaScript over objects", 1.0),
    ("node", "total of 1000 objects", "JavaScript", 12),
]


def measure():
    import js_wasm
    import laser
    env = {**os.environ}
    sp.run(["cargo", "build", "--release", "--offline", "--example", "share"], cwd=BRIDGE, check=True, env=env)
    exe = Path(env.get("CARGO_TARGET_DIR", BRIDGE / "target"), "release/examples/share")
    clang, ld = js_wasm.tools(laser)
    with tempfile.TemporaryDirectory(prefix="laser_share_") as d:
        for host, how in (("ibex", lambda to: ["--js", "-o", to / "rows.dylib"]), ("node", lambda to: ["--wasm", to])):
            folders = [Path(d, f"{host}_{k}") for k in "ab"]
            for to in folders:
                to.mkdir()
                sp.run([sys.executable, "-B", R / "laser.py", "build", BRIDGE / "rows.lsrr", *how(to)], check=True)
                for f in ("work.mjs", "race.mjs"):
                    shutil.copy(HERE / f, to)
            plain = Path(d, f"plain_{host}")
            if host == "ibex":
                sp.run([*laser.CLANG, *laser.SHIPPED, "-shared", "-fPIC", "-o", plain, HERE / "plain.c"], check=True)
            else:
                sp.run([clang, *js_wasm.FLAGS, *laser.SHIPPED, f"-fuse-ld={ld}", *(f"-Wl,{x}" for x in js_wasm.LINKED), "-o", plain, HERE / "plain.c"], check=True)
            for k in (1, 2, 3):
                out = HERE / f"{host}-{k}.csv"
                sp.run([exe, *folders, plain, out] if host == "ibex" else ["node", folders[0] / "race.mjs", *folders, plain, out], check=True)


def middle(x):
    x = sorted(x)
    return x[20], x[13], x[27]


def read(path):
    out = {}
    for r in csv.DictReader(path.open()):
        out.setdefault(r["workload"], {}).setdefault(r["way"], []).append(float(r["ns_per_call"]))
    assert all(len(x) == 41 for w in out.values() for x in w.values()), "a way without 41 rounds"
    return out


def judge():
    show = lambda r: f"{r[0]:.3f} [{r[1]:.3f}, {r[2]:.3f}]"
    runs = {h: [read(HERE / f"{h}-{k}.csv") for k in (1, 2, 3)] for h in ("ibex", "node")}
    ratio = lambda run, w, way: middle([a / b for a, b in zip(run[w]["Laser"], run[w][way])])
    L = ["Laser's time as a part of the other's: the median of 41 ratios, and where the true median lies in 97 of 100 cases, for each of three runs.", ""]
    for host, w, way, limit in LIMITS:
        r = [ratio(x, w, way) for x in runs[host]]
        says = "met" if all(x[2] <= limit for x in r) else "MISSED" if any(x[1] > limit for x in r) else "undecided"
        L.append(f"{host}  {w:<36}{way:<26}{limit:>5}  {''.join(f'{show(x):<25}' for x in r)}{says}")
    for host, all_ in runs.items():
        L += ["", f"{'Ibex' if host == 'ibex' else 'Node'}: nanoseconds for a call, the median of each run, and what part of that Laser takes"]
        for w, ways in all_[0].items():
            for way in ways:
                ns = "".join(f"{middle(x[w][way])[0]:>12.1f}" for x in all_)
                L.append(f"{w:<40}{way:<36}{ns}   {'' if way == 'Laser' else '  '.join(show(ratio(x, w, way)) for x in all_)}")
    text = "\n".join(L) + "\n"
    (HERE / "share.txt").write_text(text)
    print(text)


if __name__ == "__main__":
    if "--judge" not in sys.argv:
        measure()
    judge()
