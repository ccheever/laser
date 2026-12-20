"""One pinned driver, corpus and process protocol for all substitutions."""
import csv
import json
import random
import statistics as stat
import sys
from pathlib import Path

from compare import ARMS, OUT, PROVIDERS, WORK, build, run, save

CONTRASTS = [(a,"shipping") for a in ARMS[1:]] + [
    ("k",b) for b in PROVIDERS[1:]] + [("mixed","delegate"),("mixed","expert"),
    ("mixed","tuned"),("delegate","expert"),("delegate","tuned")]


def check():
    meta = json.loads((OUT/"build.json").read_text())
    assert set(meta)=={"shipping"}|{a+"_"+p for a in PROVIDERS for p in "ab"}
    expected = run.answers(WORK/"shipping")
    for key,info in meta.items():
        assert build.digest(WORK/key)==info["sha256"]
        assert run.answers(WORK/key)==expected,key
    save(OUT/"answers.json",expected)
    print(len(meta),"VMs matched",len(expected),"values, errors and cursors",flush=True)


def summarize(folder, dest, controls=(("repeat", "shipping"),)):
    assert controls and set(controls) <= set(CONTRASTS)
    values,rss,charges = {},{},{}
    with (folder/"timings.csv").open() as stream:
        rows = csv.DictReader(stream)
        for placement,pair,pos,arm,order in run.schedule():
            for case in order:
                r = next(rows)
                assert (r["placement"],int(r["pair"]),int(r["position"]),r["arm"],r["case"]) == (
                    placement,pair,pos,arm,case)
                data,count = run.CASES[case]
                assert int(r["bytes"])==len(data) and int(r["iters"])==count
                assert int(r["ok"])==(0 if case in run.ERRORS else count)
                snap = tuple(int(r[k]) for k in ("vm_before","vm_after","minor","major"))
                assert charges.setdefault(case,snap)==snap
                assert int(r["elapsed_ns"])>0 and int(r["rss_bytes"])>0
                key = placement,arm,pair
                assert rss.setdefault(key,int(r["rss_bytes"]))==int(r["rss_bytes"])
                values[key,case] = int(r["elapsed_ns"])/count
        assert next(rows,None) is None
    rng = random.Random(run.SEED)
    with dest.open("w") as f:
        out = csv.writer(f,lineterminator="\n")
        out.writerow("placement case arm reference ns paired lo hi noise".split())
        for p in "ab":
            for case in run.CASES:
                rows_for_case = []
                noise = .02
                for a,b in CONTRASTS:
                    va = [values[(p,a,i),case] for i in range(run.PAIRS)]
                    vb = [values[(p,b,i),case] for i in range(run.PAIRS)]
                    ratios = [x/y for x,y in zip(va,vb)]
                    draws = sorted(stat.median(rng.choices(ratios,k=run.PAIRS)) for _ in range(10000))
                    lo,hi = draws[249],draws[9749]
                    if (a, b) in controls:
                        noise = max(noise,abs(1-lo),abs(hi-1))
                    rows_for_case.append((a,b,stat.median(va),stat.median(ratios),lo,hi))
                for a,b,*metrics in rows_for_case:
                    out.writerow([p,case,a,b,*[f"{x:.6f}" for x in (*metrics,noise)]])
    for arm in ARMS:
        print(arm,"median RSS bytes",stat.median(v for k,v in rss.items() if k[1]==arm))


if __name__=="__main__":
    folder = OUT
    if sys.argv[2]=="--measure":
        check()
        run.measure(WORK,OUT)
    elif sys.argv[2]=="--replay":
        folder = Path(__file__).resolve().parent/"results"
        run.validate_answers(json.loads((folder/"answers.json").read_text()))
        OUT.mkdir(exist_ok=True)
    else:
        raise ValueError(sys.argv[2])
    dest = OUT/"ratios.csv"
    summarize(folder,dest)
    if sys.argv[2]=="--replay":
        assert dest.read_bytes()==(folder/"ratios.csv").read_bytes()
