"""Reproduce the rejected schedule and summarize paired Ibex3 liveness calls."""
import argparse
import csv
from pathlib import Path
import random
from statistics import median

HERE = Path(__file__).resolve().parent


# @ref LLP 0048.002#fourth-trial — recover a failed ordering from
# the successful one. Keep the graph address live through both gathers.
def late_load():
    src = (HERE/"adjacent.lsrm").read_text()
    pair = "    ldp w13, w14, [x9, #8]\n"
    src = src.replace(pair, "").replace("  normals:\n", "  normals:\n"+pair)
    src = src.replace("    cbz x6, done", "    eor x9, x10, x6\n    cbz x9, done")
    src = src.replace("  row:\n", "  row:\n    lsr w14, w8, #0\n")
    src = src.replace("    add x9, x8, #4\n    cmp w11, w9", "    cmp w11, w14")
    head, cold = src.split("  gather:\n")
    head, handler = head.split("  handler:\n")
    handler = handler.removesuffix("    b commit\n")
    head = head.replace("    b.ne handler\n", "    b.eq commit\n  handler:\n" + handler)
    return head + "  gather:\n" + cold.replace("x9", "x14")


def results(path):
    groups = {}
    with path.open() as source:
        for row in csv.DictReader(source):
            key = row["app"], row["comparison"], row["order"]
            ratios = [int(row[f"right{i}"])/int(row[f"left{i}"]) for i in range(12)]
            process = int(row["process"])
            trials = groups.setdefault(key, {})
            if process in trials or min(ratios) <= 0:
                raise ValueError(row)
            trials[process] = median(ratios)
    controls = ["old","rust","tuned","uncapped","noise"]
    expected = {(app, boundary+"_"+arm, order)
                for app in ("mini","dashboard") for order in ("normal","reverse")
                for boundary in ("rows","live")
                for arm in controls + (["original","specialized"] if boundary == "live" else [])}
    if set(groups) != expected:
        raise ValueError("missing or unexpected comparison")
    rng = random.Random(101)
    estimates = {}
    for key, trials in sorted(groups.items()):
        if set(trials) != set(range(15)):
            raise ValueError(key)
        values = [trials[i] for i in range(15)]
        draws = sorted(median(rng.choices(values,k=15)) for _ in range(10000))
        estimates[key] = median(values), draws[249], draws[9749]
    for app, arm in sorted({k[:2] for k in groups}):
        orders = ("normal","reverse")
        a, b = [estimates[app,arm,o] for o in orders]
        noise = arm.split("_")[0]+"_noise"
        floor = max(0.01, abs(a[0]-b[0]),
                    *(abs(val-1) for o in orders for val in estimates[app,noise,o][1:]))
        label = "clear saving" if max(a[2],b[2]) < 1-floor else ""
        show = lambda t: "%.4f [%.4f,%.4f]" % t
        print(app, arm, show(a), show(b), "floor %.4f"%floor, label)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    args = parser.add_mutually_exclusive_group(required=True)
    args.add_argument("--late-load",action="store_true")
    args.add_argument("--csv",type=Path)
    opt = parser.parse_args()
    if opt.late_load:
        print(late_load(),end="")
    else:
        results(opt.csv)
