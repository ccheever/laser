"""Keep the stock and K arms independent. Compare named tests and census bytes."""
import hashlib
import os
from pathlib import Path
import re
import shutil
import subprocess
from adapter.overlay import write


PACKAGES=("exact-core-plan","exact-core-cost")


def summarize(log,cmd,arm,code):
    text=log.read_text()
    totals=re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored",text)
    row=dict(command=" ".join(cmd),arm=arm,exit=code,passed=sum(int(a) for a,b,c in totals),
             failed=sum(int(b) for a,b,c in totals),ignored=sum(int(c) for a,b,c in totals),
             failures=sorted(re.findall(r"test (.*) \.\.\. FAILED",text)))
    if code:
        row["diagnostic"]="\n".join(l for l in text.splitlines() if l.startswith(("error","census differs","assertion ")) or "panicked at" in l)[:1000]
        row["diagnostic"]=row["diagnostic"].replace(str(log.parent),"$BUILD")
    return row


def run_arm(work,cwd,target,arm,report):
    env=dict(os.environ,CP_STYLES_LIB=str(work/"abi"),EXACT_CORE_PLAN_CENSUS_OUTPUT=str(work/(arm+".tsv")))
    if arm=="adapted":
        env["CARGO_TARGET_DIR"]=str(target)
        env["CP_STYLES_TRACE"]=str(work/"trace.tsv")
    for package in PACKAGES:
        cmd=["cargo","test","--locked","--offline","--no-fail-fast","-p",package,"--","--test-threads=1"]
        log=work/(arm+"-"+package+".log")
        with log.open("w") as f:
            status=subprocess.run(cmd,cwd=cwd,env=env,stdout=f,stderr=subprocess.STDOUT).returncode
        row=summarize(log,cmd,arm,status)
        print(row,flush=True)
        report["rungs"]["3"].append(row)


def finish(work,report,names):
    def digest(arm):
        path=work/(arm+".tsv")
        if path.exists(): return hashlib.sha256(path.read_bytes()).hexdigest()
    report["census"]={a:digest(a) for a in ("stock","adapted")}
    rows=report["rungs"]["3"]
    by_arm={}
    for arm in ("stock","adapted"):
        by_arm[arm]=[sorted(re.findall(r"^test (.+) \.\.\. (ok|FAILED|ignored)",(work/(arm+"-"+pkg+".log")).read_text(),re.M)) for pkg in PACKAGES]
    report["matches_stock"]=(all(r["passed"] and ((r["exit"]==0 and r["failed"]==0)
        or (r["exit"]==101 and r["failures"]==["app_and_declared_fixture_plans"] and r["failed"]==1))
        for r in rows) and by_arm["stock"]==by_arm["adapted"]
        and bool(digest("stock")) and digest("stock")==digest("adapted"))
    report["integration_ok"]=report["matches_stock"] and all(r["exit"]==0 for r in rows)
    trace=work/"trace.tsv"
    controls={}
    if trace.exists():
        for line in trace.read_text().splitlines():
            name,binary,test=line.split("\t")
            if name not in names or name in controls or test in ("","main","app_and_declared_fixture_plans"): continue
            pkg="exact-core-cost" if "exact-core-cost/" in binary else "exact-core-plan"
            if (test,"ok") not in by_arm["adapted"][PACKAGES.index(pkg)]: continue
            env=dict(os.environ,CP_STYLES_BYPASS=name)
            r=subprocess.run([binary,"--exact",test,"--test-threads=1"],
                env=env,cwd=work/"overlay"/"engine"/pkg.removeprefix("exact-"),capture_output=True,text=True)
            log=r.stdout+r.stderr
            (work/(name+".control")).write_text(log)
            controls[name]={"test":test,"refused":bool(r.returncode and "ContractViolation" in log and "1 failed" in log)}
    report["controls"]=controls
    report["not_exercised"]=sorted(set(names)-set(controls))
    report["adapter_entries"]=len(names)
    report["bypasses_refused"]=sum(c["refused"] for c in controls.values())
    report["parity_ok"]=bool(controls) and report["matches_stock"] and all(c["refused"] for c in controls.values())
    print({k:report[k] for k in ("matches_stock","adapter_entries","bypasses_refused","not_exercised")},flush=True)


def integrate(rust,work,target,report):
    tree=work/"overlay"
    shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns(".git","target","node_modules"))
    entries=write(tree,rust,work/"abi")
    run_arm(work,rust,target,"stock",report)
    run_arm(work,tree,work/"target","adapted",report)
    finish(work,report,entries)
