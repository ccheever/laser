"""Count actual unfiltered Cargo tests, retaining failures for the report."""
from .install import install
import re
import os
from pathlib import Path
import runpy
import shutil
from .browser import browser


def integrated(run,tree,dest,report,stock=False):
    report["browser"]=browser(tree)
    if not stock:
        joined=os.environ.get("SES_JOINED")
        install(tree,Path(joined) if joined else dest)
        if joined:
            cwd=Path.cwd()
            try:
                os.chdir("../sources")
                runpy.run_path("oracle/adapter/install.py")["install"](tree)
                os.chdir("../editing")
                runpy.run_path("oracle/adapter/install.py")["install"](tree)
            finally:
                os.chdir(cwd)
            store=tree/"session/src/abandoned.rs"
            original=store.read_text()
            tests=original[original.index("#[cfg(test)]\nmod tests {"):]
            src=Path("../archive/oracle/adapter")
            adapter=(src/"store.rs").read_text().replace("use archive_ffi as k;","use ses_bindings as k;")
            store.write_text(adapter+"\n"+tests)
            store.with_suffix("").mkdir(exist_ok=True)
            shutil.copyfile(src/"values.rs",store.with_suffix("")/"values.rs")
            report["joined_groups"]=["checks","archive","sources","editing"]
    run("cargo","build","--offline","--locked","-p","exact-cli","--bins",cwd=tree)
    os.environ["EXACT_SESSION_TEST_PREBUILT"]="1"
    os.environ.pop("EXACT_VERIFY_TEST_BINARY",None)
    counts={}
    for package in ["exact-session","exact-session-verify"]:
        p=run("cargo","test","--offline","--locked","--no-fail-fast","-p",package,cwd=tree,expect=False)
        sums=re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;",p.stdout)
        values=list(map(sum,zip(*(map(int,row) for row in sums))))
        counts[package]=dict(zip(["passed","failed","ignored"],values))
        counts[package]["exit"]=p.returncode
        counts[package]["cases_failed"]=sorted(re.findall(r"^test (.*?) \.\.\. FAILED$",p.stdout,re.M))
        counts[package]["fault_cases"]=re.findall(r"^test (.*test_faults.*) \.\.\. ok$",p.stdout,re.M)
        counts[package]["driver_cases"]=re.findall(r"^test (test_driver::tests::.*?) \.\.\. ok$",p.stdout,re.M)
        counts[package]["edit_cases"]=re.findall(r"^test (edit::.*?) \.\.\. ok$",p.stdout,re.M)
        counts[package]["archive_cases"]=re.findall(r"^test (abandoned::.*?) \.\.\. ok$",p.stdout,re.M)
        counts[package]["pinned_cases"]=re.findall(r"^test (a_checkout_pin_is_outside_.*) \.\.\. ok$",p.stdout,re.M)
        print(package,"including nested summaries",counts[package],flush=True)
        if p.returncode or not values:
            failures=re.findall(r"\nfailures:\n.*?test result: FAILED[^\n]*",p.stdout,re.S)
            detail=("\n".join(failures) or p.stderr[-3500:])
            print(detail[-3500:],flush=True)
            counts[package]["output"]=detail.replace(str(tree),"$ORACLE").replace(str(dest),"$BUILD").replace(os.environ["TMPDIR"],"$TEMP").replace(str(tree.parent),"$TARGET")
        if "error[E" in p.stderr or "could not compile" in p.stderr:
            break
    report.update(counts)
    return len(counts)==2 and all(r.get("passed") and not r["exit"] for r in counts.values())
