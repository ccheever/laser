"""Retain raw failed assertions and distinguish a matched failure from a pass."""
import os
import csv
import hashlib
import json
from pathlib import Path
import subprocess

def write(evidence):
    Path(os.getenv("P3_EVIDENCE","rotation/evidence.json")).write_text(json.dumps(evidence,indent=2)+"\n")

def compare(evidence,stock,adapted):
    all_pass = True
    agreement = {}
    for package in ("3d","hulls"):
        left, right = stock[package], adapted[package]
        same = all(left[k]==right[k] for k in ("totals","tests_sha256","failures","exit"))
        agreement[package]=same
        print(package,"stock and adapted agree",same,"passed/failed/ignored",right["totals"],flush=True)
        for side,item in (("stock",left),("adapted",right)):
            for name,reason in item["failures"]:
                print(side,name,reason[:350])
        all_pass &= same and not left["exit"] and not right["exit"]
    evidence["integration"]=dict(stock=stock,adapted=adapted,matched=agreement,passed=all_pass)
    write(evidence)
    return all_pass

def audit(build):
    reference=list(csv.DictReader(Path("mutation-survivors.tsv").open(),delimiter="\t"))
    def key(r):
        return r["file"],r["line"],r["was"],r["became"]
    actual=[]
    results=[]
    for file in Path("rotation/join").read_text().split():
        path=Path("rotation")/file
        dest=build/(path.stem+".tsv")
        cmd=["kmutate",str(path),"--root",".","--run","./check.sh audit","--max","150","--out",str(dest)]
        proc=subprocess.run(cmd)
        assert proc.returncode in (0,1)
        rows=list(csv.DictReader(dest.open(),delimiter="\t"))
        assert rows and all(row["result"] in ("refused","SURVIVED") for row in rows)
        survivors=[r for r in rows if r["result"]=="SURVIVED"]
        actual.extend(map(key,survivors))
        results.append(dict(command=cmd[:-2],exit=proc.returncode,tried=len(rows),
                            refused=len(rows)-len(survivors),survived=len(survivors),
                            source_sha256=hashlib.sha256(path.read_bytes()).hexdigest()))
    (build/"audit.json").write_text(json.dumps(results,indent=2)+"\n")
    assert sorted(actual)==sorted(map(key,reference)),actual
    return results

def diagnose_saves(stock,build,root,cmd,run):
    """Describe raw mismatches using the pin's codec. Never change the verdict."""
    import ast
    import re
    results={}
    for name,reason in stock["3d"]["failures"]:
        if name not in ("the_earlier_builds_hull_save_continues_each_tick",
                        "saved_worlds_continue_with_the_pinned_observations"):
            continue
        arrays=re.findall(r"\b(?:left|right): (\[[0-9, ]+\])",reason)
        if len(arrays)!=2:
            continue
        actual,expected=[bytes(ast.literal_eval(v)) for v in arrays]
        if not results:
            run(*cmd,root/"oracle/save.rs","-o","compact")
        path=build/(name+".bin")
        path.write_bytes(expected)
        compacted=run("./compact",path,binary=True)
        first=next((i for i,(x,y) in enumerate(zip(actual,expected)) if x!=y),
                   min(len(actual),len(expected)))
        results[name]=dict(actual_bytes=len(actual),expected_bytes=len(expected),first_difference=first,
                           actual_sha256=hashlib.sha256(actual).hexdigest(),
                           fixture_sha256=hashlib.sha256(expected).hexdigest(),
                           compacted_fixture_equals_actual=compacted==actual)
    return results
