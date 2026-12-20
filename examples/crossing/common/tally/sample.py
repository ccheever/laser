"""Paired complete-operation comparisons. Seed and rules in README.md."""
import csv
import hashlib
import json
import os
from pathlib import Path
import random
import re
from statistics import median
import subprocess as sp
import sys

HERE = Path(__file__).resolve().parent
CASES = ("tiny","spread257","spread4096","hot","late","batch","first")
PAIRS = 21
SEED = 25163

if not __debug__:
    raise RuntimeError("Enable assertions")


def schedule(arms):
    rng = random.Random(SEED)
    groups = [(p,i) for p in "AB" for i in range(PAIRS)]
    rng.shuffle(groups)
    for p,i in groups:
        cases = list(CASES)
        rng.shuffle(cases)
        order = []
        for case in cases:
            seq = list(arms)
            rng.shuffle(seq)
            order.extend((case,a) for a in seq)
        yield p,i,order


def measure(root,folder):
    meta,arms = {},None
    for p in "AB":
        exe = root/p
        info = sp.check_output([exe],text=True).splitlines()
        checked = {}
        for item in info:
            a,n = item.split(",")
            assert a not in checked and int(n)==151403
            checked[a] = int(n)
        if arms is None:
            arms = [*checked,"repeat"]
        assert arms==[*checked,"repeat"]
        text = sp.check_output(["nm","-n",exe],text=True)
        syms = dict((name,int(addr,16)) for addr,name in re.findall(
            r"^([a-f0-9]+) [tT] _(\w+)$",text,re.M))
        names = [*arms[5:-1],"o2_tally","packet","packet4","astra_two_pass","astra_grouped_pass"]
        meta[p] = dict(sha256=hashlib.sha256(exe.read_bytes()).hexdigest(),
                       bytes=exe.stat().st_size,counts=checked,
                       entry={n:hex(syms[n]) for n in names})
    for name,addr in meta["A"]["entry"].items():
        assert addr!=meta["B"]["entry"][name],name
    (folder/"build.json").write_text(json.dumps(meta,indent=2)+"\n")
    print("all entries passed",arms,flush=True)
    with (folder/"samples.csv").open("x") as file:
        out = csv.writer(file,lineterminator="\n")
        out.writerow("layout pair case arm calls ns payload sum peak".split())
        for p,i,order in schedule(arms):
            run = sp.run(["/usr/bin/time","-l",root/p,*[c+"/"+a for c,a in order]],
                         capture_output=True,check=True,text=True)
            rss = int(re.search(r"(\d+)\s+maximum resident set size",run.stderr)[1])
            rows = run.stdout.splitlines()
            assert len(rows)==len(order)
            for row,expect in zip(rows,order):
                parts = row.split(",")
                assert tuple(parts[:2])==expect
                out.writerow([p,i,*parts,rss])
            file.flush()
    return arms


def summarize(folder,path):
    data = json.loads((folder/"build.json").read_text())
    arms = [*data["A"]["counts"],"repeat"]
    assert arms==[*data["B"]["counts"],"repeat"]
    anchors = [a for a in ("tuned","ordinary","expert","required_calls","expert_calls","matched","assumed") if a in arms]
    assert anchors[0]=="tuned"
    with (folder/"samples.csv").open() as file:
        rows = csv.DictReader(file)
        found, charge, peaks = {},{},{}
        for p,i,order in schedule(arms):
            for case,arm in order:
                row=next(rows)
                assert (row["layout"],int(row["pair"]),row["case"],row["arm"])==(p,i,case,arm)
                counts=tuple(int(row[k]) for k in ["calls","payload","sum"])
                assert charge.setdefault(case,counts)==counts
                peak=int(row["peak"])
                assert peaks.setdefault((p,i),peak)==peak and peak>0
                ns=int(row["ns"])
                assert ns>0 and counts[0]>0
                found[p,i,case,arm]=ns/counts[0]
        assert next(rows,None) is None
    print("median process peak",median(peaks.values()))
    rng=random.Random(SEED)
    with path.open("w") as file:
        out=csv.writer(file,lineterminator="\n")
        out.writerow("layout case arm reference ns paired lo hi noise".split())
        for p in "AB":
            for case in CASES:
                for ref in anchors:
                    for a in ["repeat",*arms[:-1]]:
                        if a==ref or (a=="repeat" and ref!="tuned"):
                            continue
                        v=[found[p,i,case,a] for i in range(PAIRS)]
                        ratios=[x/found[p,i,case,ref] for i,x in enumerate(v)]
                        dist=sorted(median(rng.choices(ratios,k=PAIRS)) for _ in range(10000))
                        lo,hi=dist[249],dist[9749]
                        if a=="repeat":
                            noise=max(.02,abs(lo-1),abs(hi-1))
                        out.writerow([p,case,a,ref,*[f"{x:.6f}" for x in
                            (median(v),median(ratios),lo,hi,noise)]])


if __name__=="__main__":
    work=Path(sys.argv[1]).resolve()
    if sys.argv[2]=="--measure":
        out=work/"results"
        out.mkdir()
        measure(work,out)
        summarize(out,out/"ratios.csv")
    elif sys.argv[2]=="--replay":
        dest=work/"replay.csv"
        for name in ("results","sensitivity"):
            summarize(HERE/name,dest)
            assert dest.read_bytes()==(HERE/name/"ratios.csv").read_bytes()
    else:
        raise ValueError(sys.argv[2])
