"""Count actual unfiltered Cargo tests, retaining failures for the report."""
from .install import install
import re


def integrated(run,tree,dest,report):
    install(tree,dest)
    run("cargo","build","--offline","--locked","-p","exact-cli","--bins",cwd=tree)
    import os
    os.environ["EXACT_SESSION_TEST_PREBUILT"]="1"
    os.environ.pop("EXACT_VERIFY_TEST_BINARY",None)
    counts={}
    for package in ["exact-session","exact-session-verify"]:
        p=run("cargo","test","--offline","--locked","--no-fail-fast","-p",package,cwd=tree,expect=False)
        sums=re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;",p.stdout)
        values=list(map(sum,zip(*(map(int,row) for row in sums))))
        counts[package]=dict(zip(["passed","failed","ignored"],values))
        counts[package]["exit"]=p.returncode
        print(package,counts[package],flush=True)
        if p.returncode or not values:
            failures=re.findall(r"\nfailures:\n.*?test result: FAILED[^\n]*",p.stdout,re.S)
            detail=("\n".join(failures) or p.stderr[-3500:])
            print(detail[-3500:],flush=True)
            counts[package]["output"]=detail.replace(str(tree),"$ORACLE").replace(str(dest),"$BUILD")
        if "error[E" in p.stderr or "could not compile" in p.stderr:
            break
    report.update(counts)
    return len(counts)==2 and all(r.get("passed") and not r["exit"] for r in counts.values())
