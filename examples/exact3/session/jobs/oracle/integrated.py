"""Build the untouched suites in scratch against each session implementation."""
import os
from pathlib import Path
import re
import runpy
import secrets
import shutil
import sys
import time
from adapter.install import install

sys.path.append(str(Path("../checks/oracle").resolve()))
from counts import totals


def link(tree,dest):
    # Use the lead's digest-keyed binding package. No other overlays.
    setup=runpy.run_path("../checks/oracle/adapter/install.py")["install"]
    setup.__globals__["overlays"]=lambda _: {}
    shutil.copyfile(dest/"libjobs.a",dest/"libsession.a")
    shutil.copyfile(dest/"jobs.rs",dest/"session.rs")
    setup(tree,dest)
    install(tree)


def clean(text,tree,dest):
    return text.replace(str(tree),"$TREE").replace(str(dest),"$BUILD").replace(
        str(tree.parent),"$TARGET").replace(os.environ["TMPDIR"],"$TEMP")


def environment(tree):
    env=os.environ.copy()
    env.update(EXACT_SESSION_TEST_PREBUILT="1")
    for name in ("EXACT_VERIFY_TEST_BINARY","RUST_TEST_THREADS"):
        env.pop(name,None)
    from typescript import configure
    configure(env,tree)
    browser=runpy.run_path("../checks/oracle/adapter/browser.py")["browser"](tree)
    if not env.get("CHROME") and browser=="unavailable":
        cache=Path.home()/"Library/Caches/ms-playwright"
        available=sorted(cache.glob("chromium_headless_shell-*/chrome-headless-shell-*/chrome-headless-shell"))
        if available:
            env["CHROME"]=str(available[-1])
            browser=available[-1].parents[1].name
    return env,browser


def suite(run,tree,dest,env,label):
    print("Running",label,flush=True)
    result={}
    run("cargo","build","--offline","--locked","-p","exact-cli","--bins",cwd=tree,env=env)
    for name in ("exact-session","exact-session-verify","handles_web"):
        pkg="exact-session" if name=="handles_web" else name
        args=["--test","handles_web","--","--ignored"] if name=="handles_web" else ["--"]
        started=time.monotonic()
        p=run("cargo","test","--offline","--locked","--no-fail-fast","-p",pkg,*args,
              "--test-threads=1",cwd=tree,env=env,raw=True,allow_failure=True)
        (tree.parent/(label+"-"+name+".log")).write_text(p.stdout+p.stderr)
        counts=totals(p.stdout)
        counts["exit"]=p.returncode
        counts["seconds"]=round(time.monotonic()-started,3)
        counts["job_cases"]=re.findall(r"^test ((?:handles::tests::|paint_requests::tests::|handles_survive_|pending_host_wait_|seeded_handle_|hourly_handles_web).*?) \.\.\. ok$",p.stdout,re.M)
        if p.returncode:
            failures=re.findall(r"\nfailures:\n.*?test result: FAILED[^\n]*",p.stdout,re.S)
            counts["output"]=clean("\n".join(failures) or (p.stdout+p.stderr)[-4000:],tree,dest)
        print(label,name,{k:v for k,v in counts.items() if k!="output"},flush=True)
        if not counts["passed"] and not counts["failed"]:
            print(clean(p.stderr[-4000:],tree,dest))
            raise RuntimeError(name+" did not run")
        result[name]=counts
    return result


def integrated(run,tree,dest,report):
    # Darwin allows 103 bytes. claim() appends a PID and nanoseconds.
    short=tree.parent.parent/secrets.token_hex(3)
    short.mkdir(mode=0o700)
    try:
        os.environ["TMPDIR"]=str(short)
        return paired(run,tree,dest,report)
    finally:
        os.environ["TMPDIR"]=str(dest)
        shutil.rmtree(short)


def paired(run,tree,dest,report):
    env,browser=environment(tree)
    report["browser"]=browser
    report["stock"]=suite(run,tree,dest,env,"stock")
    link(tree,dest)
    report["linked"]=suite(run,tree,dest,env,"linked")
    same=True
    for pkg,stock in report["stock"].items():
        linked=report["linked"][pkg]
        for key in ("passed","failed","ignored","cases_failed","exit","job_cases"):
            same &= stock[key]==linked[key]
    from adapter.runtime import controls
    report["adapter_controls_ok"]=controls(run,tree,env,report)
    report["same_results"]=same
    report["passed"]=report["adapter_controls_ok"] and same and all(c["exit"]==0 for c in report["linked"].values())
    return same and report["adapter_controls_ok"]
