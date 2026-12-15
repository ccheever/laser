"""Retain raw failed assertions and distinguish a matched failure from a pass."""
import csv
import hashlib
import json
from pathlib import Path
import subprocess

def write(evidence):
    Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")

def compare(evidence,stock,adapted):
    all_pass = True
    for package in ("3d","hulls"):
        left, right = stock[package], adapted[package]
        same = all(left[k]==right[k] for k in ("totals","tests_sha256","failures","exit"))
        print(package,"stock and adapted agree",same,"passed/failed/ignored",right["totals"],flush=True)
        for side,item in (("stock",left),("adapted",right)):
            for name,reason in item["failures"]:
                print(side,name,reason[:350])
        all_pass &= same and not left["exit"] and not right["exit"]
    evidence["integration"]=dict(stock=stock,adapted=adapted,passed=all_pass)
    write(evidence)
    return all_pass

def audit(build):
    reference=list(csv.DictReader(Path("mutation-survivors.tsv").open(),delimiter="\t"))
    actual=[]
    results=[]
    for file in Path("rotation/join").read_text().split():
        path=Path("rotation")/file
        dest=build/(path.stem+".tsv")
        cmd=["kmutate",str(path),"--root",".","--run","./check.sh audit","--out",str(dest)]
        proc=subprocess.run(cmd)
        assert proc.returncode in (0,1)
        rows=list(csv.DictReader(dest.open(),delimiter="\t"))
        assert rows and all(row["result"] in ("refused","SURVIVED") for row in rows)
        survivors=[r for r in rows if r["result"]=="SURVIVED"]
        actual.extend((r["file"],r["line"]) for r in survivors)
        results.append(dict(command=cmd[:-2],tried=len(rows),survived=len(survivors),
                            source_sha256=hashlib.sha256(path.read_bytes()).hexdigest()))
    assert sorted(actual)==sorted((r["file"],r["line"]) for r in reference)
    return results
