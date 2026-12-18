"""Measure verification and standalone checker memory on Darwin. See README."""
import csv
import json
import os
from pathlib import Path
from random import Random
from statistics import median
import subprocess
import sys

HERE = Path(__file__).resolve().parent
INPUTS = {"fern":HERE.parent/"fern/pyramid.lsrk", "count":HERE/"counted.lsrk",
          "records":HERE/"records.lsrk"}
TOOLS = {"prior":("PRIOR","PRIOR_CHECK"), "current":("LASER","LASER_LEAN_CHECK")}
FIELDS = ["trial","case","version","elapsed_ms","lean_ms","maxrss","checker_rss",
          "bytes","approved","sites"]


def timed(args,env):
    p = subprocess.run(["/usr/bin/time","-l",*args],text=True,env=env,capture_output=True,check=True)
    size = next(r for r in p.stderr.splitlines() if "maximum resident set size" in r)
    return json.loads(p.stdout),int(size.split()[0])


def measure(work):
    work.mkdir()
    rng = Random(140)
    with (work/"cost.csv").open("x") as f:
        out = csv.writer(f,lineterminator="\n")
        out.writerow(FIELDS)
        for trial in range(-3,31):
            for case in rng.sample(list(INPUTS),len(INPUTS)):
                for name in rng.sample(list(TOOLS),2):
                    exe,check = [os.environ[k] for k in TOOLS[name]]
                    witness = work/f"{case}-{name}.lsrw"
                    env = dict(os.environ,LASER_LEAN_CHECK=check,LASER_DUMP_LSRW=str(witness))
                    v,a = timed([exe,"verify",INPUTS[case],"--explain","--json"],env)
                    mask,b = timed([check,witness],env)
                    sites = sum(len(m["approved_sites"]) for m in mask["fn_masks"])
                    if sites!=v["lean_approved_sites"]:
                        raise ValueError("replay disagrees")
                    if trial>=0:
                        out.writerow([trial,case,name,v["elapsed_ms"],v["lean_ms"],a,b,
                                      witness.stat().st_size,sites,v["lean_total_sites"]])


if __name__=="__main__":
    root = HERE
    if len(sys.argv)==2:
        root = Path(sys.argv[1]).resolve()
        measure(root)
    with (root/"cost.csv").open() as file:
        data = list(csv.DictReader(file))
    print(*FIELDS[1:])
    for case in INPUTS:
        for name in TOOLS:
            rows = [r for r in data if r["case"]==case and r["version"]==name]
            if len(rows)!=31:
                raise ValueError("incomplete trials")
            print(case,name,*(median(float(r[k]) for r in rows) for k in FIELDS[3:]))
