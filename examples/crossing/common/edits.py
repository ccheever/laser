"""Measure the same two obligation edits on actual saved caller words."""
import csv
import json
import os
from pathlib import Path
import random
import statistics
import subprocess as sp
import sys
from tempfile import TemporaryDirectory
import time

from cuts import HERE, contract


def obligations(reports, windows, key, broken):
    leaf = reports[key]["leaf"]
    lines = ["import Return","open Return","set_option maxRecDepth 4000"]
    for i,window in enumerate(windows[key]):
        pc = int(leaf["bl"][i],16)
        pre,bl,*code = map(lambda x:int(x,16),window)
        convention,demand,n = contract(key,i)
        assert n==len(code)
        if i==1 and broken:
            # The edit changes the provider promise at one of the two sites.
            convention = ".out32 3 0 752" if convention.startswith(".out") else ".reg 1"
        site = f"⟨{pc}, {leaf['address']}, {pre}, {bl}, {code}⟩"
        lines += [f"example : check ({convention}) ({demand}) {site} = true := by decide +kernel"]
    return "\n".join(lines)+"\n"


def trial(folder):
    reports,windows = [json.loads((HERE/"results"/p).read_text()) for p in ("build.json","cuts.json")]
    rng = random.Random(19357)
    env = dict(os.environ,LEAN_PATH=str(folder))
    lean = ["lean","-j2","-DwarningAsError=true"]
    sp.run([*lean,"-o",folder/"Return.olean","Return.lean"],cwd=HERE,env=env,check=True)
    with Path(sys.argv[1]).open("x") as file:
        out = csv.writer(file,lineterminator="\n")
        out.writerow(["pair","image","change","elapsed_ns"])
        for i in range(21):
            order = ["k","mixed","delegate"]
            rng.shuffle(order)
            for arm in order:
                key = arm+("_a" if i%2==0 else "_b")
                path = folder/(key+".lean")
                for broken in (True,False):
                    text = obligations(reports,windows,key,broken)
                    start = time.monotonic_ns()
                    path.write_text(text)
                    run = sp.run([*lean,path],cwd=HERE,env=env,text=True,stdout=sp.PIPE,stderr=sp.STDOUT)
                    ns = time.monotonic_ns()-start
                    if broken:
                        assert run.returncode==1 and "is false" in run.stdout and ":5:" in run.stdout,run.stdout
                    else:
                        assert run.returncode==0,run.stdout
                    out.writerow([i,key,"wrong" if broken else "restored",ns])


if __name__=="__main__":
    with TemporaryDirectory() as d:
        trial(Path(d))
    with Path(sys.argv[1]).open() as file:
        rows = list(csv.DictReader(file))
    for arm in ("k","mixed","delegate"):
        for change in ("wrong","restored"):
            sample = [int(r["elapsed_ns"])/1e6 for r in rows
                      if r["image"].startswith(arm) and r["change"]==change]
            print(arm,change,len(sample),round(statistics.median(sample),2),"ms")
