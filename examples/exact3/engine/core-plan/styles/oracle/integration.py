import os
from pathlib import Path
import re
import shutil
import subprocess
from adapter.overlay import write


def integrate(rust,work,target,report):
    tree=work/"overlay"
    shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns(".git","target","node_modules"))
    abi=work/"abi"
    write(tree,rust,abi)
    for arm,cwd in [("stock",rust),("adapted",tree)]:
        env=dict(os.environ,CP_STYLES_LIB=str(abi),EXACT_CORE_PLAN_CENSUS_OUTPUT=str(work/(arm+".tsv")))
        if arm=="adapted":
            env["CARGO_TARGET_DIR"]=str(target/"styles-overlay")
        for package in ["exact-core-plan","exact-core-cost"]:
            cmd=["cargo","test","--locked","--offline","--no-fail-fast","-p",package,"--","--test-threads=1"]
            log=work/(arm+"-"+package+".log")
            with log.open("w") as f:
                status=subprocess.run(cmd,cwd=cwd,env=env,stdout=f,stderr=subprocess.STDOUT).returncode
            s=log.read_text()
            totals=re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed",s)
            row=dict(command=" ".join(cmd),arm=arm,exit=status,passed=sum(int(a) for a,b in totals),
                     failed=sum(int(b) for a,b in totals),failures=re.findall(r"test (.*) \.\.\. FAILED",s))
            if status:
                row["diagnostic"]=s[-800:].replace(str(work),"$BUILD").replace(str(rust),"$RUST_TREE")
            print(row,flush=True)
            report["rungs"]["3"].append(row)
    report["integration_ok"]=all(r["exit"]==0 and r["passed"] for r in report["rungs"]["3"])
