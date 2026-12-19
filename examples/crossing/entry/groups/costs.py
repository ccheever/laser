"""Paired grouped-entry experiment. Reanalyze with python3 costs.py times.csv."""
from collections import Counter, defaultdict
import csv
from itertools import permutations
import os
from pathlib import Path
import random
from statistics import median, quantiles
import sys

inputs = {
    "lift": ("ordered scalar rust tuned", "three mixed old strict"),
    "repair": ("rust scalar select simple tuned", "old branch add"),
    "ribbon": ("rust scalar tuned", "four sixteen old"),
    "echo": ("rust scalar", ""),
}
primary = [(name, n) for name in inputs for n in [0, 257, 4096, 1048576]]
primary += [("dense", 4096), ("cluster", 4096)]
inputs["unrolled"] = ("rust scalar three four six eight", "")
unrolled = [("unrolled", n) for name, n in primary if name == "echo"]
seeded = [(name, n) for name, n in primary if name in {"lift","repair","dense","cluster"}]
series = {"times.csv": primary, "echo-times.csv": unrolled, "seed-times.csv": seeded}
header = "placement,round,workload,size,arm,batch,ns\n"


def methods(name, cases):
    rust, extra = inputs.get(name, inputs["repair"])
    if cases == seeded:
        extra = "previous control" if name == "lift" else "previous"
    return rust.split(), extra.split()


def require(ok, ctx):
    if not ok:
        raise ValueError(ctx)


def read(path, calibration=False, cases=primary):
    groups = defaultdict(list)
    with path.open() as stream:
        require(next(stream) == header, path)
        for p, r, name, n, arms, batch, times in csv.reader(stream):
            key = int(p), name, int(n)
            require(len(arms.split()) == len(times.split()), key)
            samples = dict(zip(arms.split(), map(int, times.split())))
            rust, extra = methods(name, cases)
            require(set(samples) == {"k","same","copy","repeat",*rust,*extra} and
                    len(samples) == len(arms.split()) and min(samples.values()) > 0, key)
            require(int(batch) == (max(1, 262144//int(n)) if int(n) else 32768), key)
            require(int(r) == len(groups[key])+1, key)
            groups[key].append(samples)
    require(set(groups) == {(p,k,n) for p in range(2) for k,n in cases}, path)
    lengths = {len(rows) for rows in groups.values()}
    require(lengths == {12} if calibration else len(lengths) == 1 and lengths.pop()%60 == 0, path)
    if not calibration:
        for key, rows in groups.items():
            for block in blocks(rows):
                all_arms = set(block[0])
                for col in zip(*block):
                    require(set(col) == all_arms, key)
                adj = Counter((x,y) for row in block for x,y in zip(row,list(row)[1:]))
                require(adj == Counter(permutations(all_arms,2)),key)
    return groups


def blocks(rows):
    width = len(rows[0])
    return [rows[i:i+width] for i in range(0,len(rows),width)]


def best(rows, rust):
    return min(rust,key=lambda a: median(r[a] for r in rows))


def measure(t, images, rounds, cases=primary):
    filename = next(name for name, group in series.items() if group == cases)
    require(rounds > 0 and rounds%60 == 0, rounds)
    for name, n in cases:
        os.environ.pop(f"REPEAT_{name}_{n}",None)
    cal = t.out/filename.replace("times.csv","calibration.csv")
    with cal.open("w") as stream:
        stream.write(header)
        for i, image in enumerate(images):
            stream.writelines(t.paired(t.run([image,"time","12",str(i)])))
    print("calibrated",flush=True)
    choices = read(cal,True,cases)
    score = t.out/filename
    with score.open("w") as stream:
        stream.write(header)
        for i, image in enumerate(images):
            for name, n in cases:
                arm = best(choices[i,name,n],methods(name, cases)[0])
                os.environ[f"REPEAT_{name}_{n}"] = arm
            stream.writelines(t.paired(t.run([image,"time",str(rounds),str(i)])))
            print("timed",i,flush=True)
    report(score)


def spread(rows, a, b):
    q1, _, q3 = quantiles([r[a]/r[b] for r in rows],method="inclusive")
    return max(abs(1-q1),abs(1-q3))


def estimate(rows, a, b, floor):
    data = [[r[a]/r[b] for r in block] for block in blocks(rows)]
    mids = list(map(median,data))
    mid = median(sum(data,[]))
    randomizer = random.Random(239)
    samples = sorted(median(sum(randomizer.choices(data,k=len(data)),[]))
                     for _ in range(2000))
    hi = samples[1949]
    win = mid < 1-floor and max(mids) < 1 and hi < 1
    return win, (f"{a}/{b} {mid:.4f} [{samples[50]:.4f},{hi:.4f}] "
                 f"blocks {min(mids):.4f}..{max(mids):.4f}")


def report(score):
    cases = series[score.name]
    cal = read(score.with_name(score.name.replace("times.csv","calibration.csv")),True,cases)
    data = read(score,False,cases)
    for name, n in cases:
        rust, extra = methods(name, cases)
        wins = True
        for p in range(2):
            key = p, name, n
            rows = data[key]
            duplicate = best(cal[key], rust)
            chosen = best(rows, rust)
            ks = spread(rows,"k","same")
            rs = spread(rows,duplicate,"repeat")
            floor = max(.02,ks,rs)
            print(name,n,p,"repeat",duplicate,"best",chosen,
                  f"spread {ks:.4f} {rs:.4f} ns {median(r['k'] for r in rows):.0f}")
            for tag in rust+["same","copy","repeat"]+extra:
                win, text = estimate(rows,"k",tag,floor)
                print(" ",text)
                if tag in rust or tag == "repeat":
                    wins &= win
            if name == "lift" and cases == primary:
                for a,b in [("three","scalar"),("mixed","three")]:
                    print(" ",estimate(rows,a,b,floor)[1])
        print("gate",name,n,"win" if wins else "open")


if __name__ == "__main__":
    report(Path(sys.argv[1]))
