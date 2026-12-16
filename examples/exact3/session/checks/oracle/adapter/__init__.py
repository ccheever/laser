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
                os.chdir("../jobs")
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
            report["joined_groups"]=["checks","archive","sources","jobs","editing"]
            if os.environ.get("SES_TRANSPORT")=="1":
                for filename in ("client.rs","directories.rs"):
                    shutil.copyfile(Path("../transport/oracle/adapter",filename),store.parent/filename)
                report["joined_groups"].insert(3,"transport")
    run("cargo","build","--offline","--locked","-p","exact-cli","--bins",cwd=tree)
    os.environ["EXACT_SESSION_TEST_PREBUILT"]="1"
    os.environ.pop("EXACT_VERIFY_TEST_BINARY",None)
    counts={}
    for package in ["exact-session","exact-session-verify","exact-session-host-engine"]:
        p=run("cargo","test","--offline","--locked","--no-fail-fast","-p",package,"--","--test-threads=1",cwd=tree,expect=False)
        from counts import totals
        log=tree.parent/(("stock_" if stock else "linked_")+package+".log")
        log.write_text(p.stdout+"\n"+p.stderr)
        counts[package]=totals(p.stdout)
        counts[package]["exit"]=p.returncode
        counts[package]["fault_cases"]=re.findall(r"^test (.*test_faults.*) \.\.\. ok$",p.stdout,re.M)
        counts[package]["driver_cases"]=re.findall(r"^test (test_driver::tests::.*?) \.\.\. ok$",p.stdout,re.M)
        counts[package]["edit_cases"]=re.findall(r"^test (edit::.*?) \.\.\. ok$",p.stdout,re.M)
        counts[package]["job_cases"]=re.findall(r"^test ((?:handles::tests::|paint_requests::tests::|handles_survive_|pending_host_wait_|seeded_handle_).*?) \.\.\. ok$",p.stdout,re.M)
        counts[package]["archive_cases"]=re.findall(r"^test (abandoned::.*?) \.\.\. ok$",p.stdout,re.M)
        counts[package]["pinned_cases"]=re.findall(r"^test (a_checkout_pin_is_outside_.*) \.\.\. ok$",p.stdout,re.M)
        print(package,"unfiltered totals",counts[package],flush=True)
        if p.returncode or not counts[package]["passed"]:
            failures=re.findall(r"\nfailures:\n.*?test result: FAILED[^\n]*",p.stdout,re.S)
            detail=("\n".join(failures) or p.stderr[-3500:])
            print(detail[-3500:],flush=True)
            counts[package]["output"]=detail.replace(str(tree),"$ORACLE").replace(str(dest),"$BUILD").replace(os.environ["TMPDIR"],"$TEMP").replace(str(tree.parent),"$TARGET")
        if "error[E" in p.stderr or "could not compile" in p.stderr:
            break
    if os.environ.get("SES_JOINED") and len(counts)==3:
        p=run("cargo","test","--offline","--locked","-p","exact-session","--test",
              "handles_web","--","--ignored","--test-threads=1",cwd=tree,expect=False)
        web=totals(p.stdout)
        web["exit"]=p.returncode
        if p.returncode:
            web["output"]=(p.stdout+p.stderr)[-3500:].replace(str(tree),"$ORACLE").replace(
                str(dest),"$BUILD").replace(os.environ["TMPDIR"],"$TEMP").replace(str(tree.parent),"$TARGET")
        report["handles_web"]=web
        print("hourly browser handles",web,flush=True)
    report.update(counts)
    if "handles_web" in report and (web["exit"] or web["passed"]!=1):
        return False
    return len(counts)==3 and all(r.get("passed") and not r["exit"] for r in counts.values())
