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
    names={}
    for key in ("session","dependent"):
        original,adapted=(Counter(row[key]["cases_failed"]) for row in (stock,linked))
        names[key]=dict(linked_only=sorted((adapted-original).elements()),
                        stock_only=sorted((original-adapted).elements()),
                        common=sum((original & adapted).values()))
    report["failure_comparison"]=names
    # A missing filter or failed tool build must never give credit.
    expected={"assigned":16,"chromium":9,"dependent":14,"session":1}
    report["passed"]=all(row["cli"]["exit"]==0 and
        all(row[key]["exit"]==0 and row[key]["passed"]>=minimum
            for key,minimum in expected.items()) for row in (stock,linked))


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
            report["bypass"],report["trace"],report["original_methods"]=fault_checks(tree,dest,run)
            report["binding_entries"]=len(report["original_methods"])
            report["refused"]={key:sum(row[0]==key and row[-1] for row in report["bypass"])
                               for key in ("SES_SKIP","SES_REPLACE","SES_ORIGINAL")}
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
