"""Compare stock and linked probes and collect the Rust test outcomes."""
import json
from collections import Counter
import os
from pathlib import Path
import shutil
import sys
from adapter.install import install
from adapter.faults import fault_checks
from measure import measure
from projection import select_env,scratch,compare,cargo,packages


def reset(tree):
    original=Path(os.environ["RUST_TREE"])
    for path in ("Cargo.lock","session/Cargo.toml","session/src/hosts/style.rs","session/src/hosts/undo.rs"):
        shutil.copyfile(original/path,tree/path)
    if (tree/"session/ses_bindings").exists():
        shutil.rmtree(tree/"session/ses_bindings")


def assess(report):
    stock,linked=(report[method] for method in ("stock","linked"))
    comparisons={}
    matches=all(row["cli"]["exit"]==0 for row in (stock,linked))
    matches &= stock["vectors"]==linked["vectors"]
    clean=True
    for key in ("assigned","chromium","dependent","session"):
        a,b=stock[key],linked[key]
        def failed(row):
            if "cases" in row:
                return Counter(name for name,status in row["cases"].items() if status=="FAILED")
            return Counter(row["cases_failed"])
        for row in (a,b):
            # No evidence if the filter was empty, the build failed,
            # Cargo crashed or the transcript omitted a failure list.
            matches &= row["passed"]+row["failed"]>0
            matches &= sum(failed(row).values())==row["failed"]
            matches &= row["exit"]==(101 if row["failed"] else 0)
            clean &= row["exit"]==0
        original,adapted=map(failed,(a,b))
        same=original==adapted and all(a.get(field)==b.get(field)
            for field in ("passed","failed","ignored","cases","nested","exit"))
        comparisons[key]=dict(linked_only=sorted((adapted-original).elements()),
                              stock_only=sorted((original-adapted).elements()),
                              common=sum((original & adapted).values()),matches=same)
        matches &= same
    matches &= {k for k,v in stock["assigned"]["cases"].items() if v=="ignored"}==set(stock["chromium"]["cases"])
    if "trace" in report:
        matches &= set(report["trace"])=={k for k,v in stock["assigned"]["cases"].items() if v=="ok"}
    report["failure_comparison"]=comparisons
    report["matches_stock"]=matches
    report["passed"]=matches and clean


def live(target,dest,run,report,save,steps):
    tree=target/"host_tree"
    select_env(target)
    if "clean" in steps:
        report["browser"]=scratch(tree)
    if "record" in steps:
        measure(tree,dest,run)
        for name in ("undo.json","style.json"):
            shutil.copyfile(dest/name,Path("oracle")/name)
        return
    for method in ["stock","linked"]:
        if method not in steps:
            continue
        reset(tree)
        if method=="linked":
            install(tree,dest)
        result=report.setdefault(method,{})
        if "probe" in steps:
            result["vectors"]=compare(tree,dest,run)
            print(method,result["vectors"],flush=True)
            save()
        if "packages" in steps:
            packages(tree,result,save)
            save()
        if "faults" in steps and method=="linked":
            report["bypass"],report["trace"],report["original_methods"],report["browser_trace"]=fault_checks(tree,dest,run)
            report["browser_reached_k"]=sorted(k for k,v in report["browser_trace"].items()
                                               if v["passed"] and "ses_host_undo" in v["calls"])
            report["binding_entries"]=len(report["original_methods"])
            report["refused"]={key:sum(row[0]==key and row[-1] for row in report["bypass"])
                               for key in ("SES_SKIP","SES_REPLACE","SES_ORIGINAL","SES_SITE")}
            report["trace_command"]="$TARGET/host_k/unit --exact <test> --nocapture with SES_TRACE=1"
            report["fault_command"]="$TARGET/host_k/unit <case> --nocapture --test-threads=1 with SES_TRACE=1 and the indicated override"
            save()
    if all("session" in report.get(name,{}) for name in ("stock","linked")) and "packages" in steps:
        assess(report)
        save()
    if "bypass" in report:
        assert all(row[-1] for row in report["bypass"])


if __name__=="__main__":
    import run as driver
    path=driver.dest/"live.json"
    if path.exists():
        driver.report.update(json.loads(path.read_text()))
    driver.phase=driver.report.setdefault("rung3",{})
    def save():
        path.write_text(json.dumps(driver.report,indent=2)+"\n")
    try:
        live(driver.target,driver.dest,driver.run,driver.phase,save,sys.argv[1:])
    finally:
        save()
