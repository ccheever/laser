from pathlib import Path
import os, re, subprocess, shutil, hashlib, shlex
from .prepare import prepare

# Cargo's package hashes may match in different workspace copies.
# Keep the oracle and adapted packages in different target directories.
def integrated(work,tree,run,evidence):
    dest=prepare(work,tree,run)
    results=[]
    cmd=["cargo","test","--offline","--locked","--no-fail-fast","-p","exact-core-plan","-p","exact-core-cost","--","--test-threads=2"]
    for side,cwd in [("stock",tree),("adapted",dest)]:
        env=os.environ.copy()
        path=work/(side+".tsv")
        env["EXACT_CORE_PLAN_CENSUS_OUTPUT"]=str(path)
        path.unlink(missing_ok=True)
        if side=="adapted":
            env["CP_CATALOGUE_ABI"]=str(work/"abi")
            env["CARGO_TARGET_DIR"]=str(work/"target")
        print(side,shlex.join(cmd),flush=True)
        log=work/(side+".log")
        with log.open("w") as f:
            status=subprocess.call(cmd,cwd=cwd,env=env,stdout=f,stderr=subprocess.STDOUT)
        output=log.read_text()
        totals={}
        cases=[]
        for suite,body in re.findall(r"^\s*(Running [^\n]+|Doc-tests [^\n]+)\n(.*?)(?=^\s*(?:Running |Doc-tests )|\Z)",output,re.M|re.S):
            package="cost" if "core_cost" in suite or "core-cost" in suite else "plan"
            for ok,bad,ignore in re.findall(r"test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored",body):
                totals[package]=[a+int(b) for a,b in zip(totals.get(package,[0,0,0]),[ok,bad,ignore])]
            cases.extend(re.findall("^test (.+?) [.]{3} (ok|FAILED|ignored)",body,re.M))
        failures=[re.sub(r"\(\d+\) panicked","panicked",l.strip()) for l in output.splitlines() if re.search(r'FAILED$|^error|census differs|panicked at',l)]
        record=dict(side=side,command=shlex.join(cmd),exit=status,passed_failed_ignored=totals,failures=failures,
                    census_sha256=hashlib.sha256(path.read_bytes()).hexdigest() if path.exists() else None)
        if path.exists():
            record["first_counts"]=path.read_text().splitlines()[:3]
        print(record,flush=True)
        evidence["rungs"]["3"].append(record)
        results.append((record,sorted(cases)))
    evidence["same_cases"]=results[0][1]==results[1][1] and bool(results[0][1])
    evidence["same_census"]=bool(results[0][0]["census_sha256"]) and (work/"adapted.tsv").exists() and (work/"stock.tsv").read_bytes()==(work/"adapted.tsv").read_bytes()
    return all(r["exit"]==0 for r,_ in results) and evidence["same_cases"] and evidence["same_census"]
