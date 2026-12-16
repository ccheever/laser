"""Build the CLI before the unmodified tests snapshot its executable."""
from pathlib import Path
import collections, hashlib, json, os, re, runpy, shutil, subprocess
from shlex import join
from adapter.install import install

def inventory(tree):
    files=(tree/"session/tests").rglob("*.rs")
    return {str(p.relative_to(tree)):hashlib.sha256(p.read_bytes()).hexdigest() for p in files}

def packages(src,tree,target,library=None):
    if tree.resolve()==src.resolve(): raise ValueError("use a scratch copy")
    if tree.exists(): shutil.rmtree(tree)
    shutil.copytree(src,tree,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
    env=dict(os.environ,CARGO_PROFILE_DEV_DEBUG="0",CARGO_NET_OFFLINE="true",EXACT_SESSION_TEST_PREBUILT="1")
    env.pop("RUST_TEST_THREADS",None)
    env.pop("EXACT_VERIFY_TEST_BINARY",None)
    tmp=target.parent/"ct"
    tmp.mkdir(exist_ok=True)
    env["TMPDIR"]=str(tmp)
    runpy.run_path("../oracle/typescript.py")["configure"](env,tree)
    result=dict(browser=runpy.run_path("../checks/oracle/adapter/browser.py")["browser"](tree))
    if library: install(tree,library)
    assert inventory(src)==inventory(tree)
    result["test_digest"]=hashlib.sha256(json.dumps(inventory(tree),sort_keys=True).encode()).hexdigest()
    totals=runpy.run_path("../checks/oracle/counts.py")["totals"]
    def cargo(name,verb,*opts):
        cmd=["cargo",verb,"--offline","--locked",*opts]
        print(tree.name,join(cmd),flush=True)
        p=subprocess.run(cmd,cwd=tree,env=env,capture_output=True,text=True)
        (target/(tree.name+"-"+name+".log")).write_text(p.stdout+p.stderr)
        summary=totals(p.stdout) if verb=="test" else {}
        summary.update(exit=p.returncode,command=join(cmd))
        if p.returncode:
            msg="\n".join(re.findall(r"\nfailures:\n.*?test result: FAILED[^\n]*",p.stdout,re.S)) or p.stderr[-5000:]
            summary["output"]=msg.replace(str(tree),"$ORACLE").replace(str(tmp),"$TEMP").replace(str(target),"$TARGET")
        result[name]=summary
        if verb=="test":
            print(name,summary["passed"],summary["failed"],summary["ignored"],summary["cases_failed"],flush=True)
        elif p.returncode:
            print(summary["output"])
            raise RuntimeError("CLI build failed")
    cargo("build","build","-p","exact-cli","--bins")
    for package in ("exact-session","exact-session-host-engine"):
        cargo(package,"test","--no-fail-fast","-p",package,"--","--test-threads=1")
    cargo("notes","test","-p","exact-session","--test","notes_cli","--","--include-ignored","--test-threads=1")
    cargo("feed","test","-p","exact-session","--test","interfaces_cli","--","--include-ignored","--test-threads=1")
    return result

def compare(report,src,target,work):
    stock=report["stock"]=packages(src,target/"stock",target)
    linked=report["rung3"]=packages(src,target/"linked",target,work)
    matched=stock["test_digest"]==linked["test_digest"]
    for name in ("exact-session","exact-session-host-engine","notes","feed"):
        a,b=stock[name],linked[name]
        diff=collections.Counter(b["cases_failed"])-collections.Counter(a["cases_failed"])
        b["new_failures"]=sorted(diff.elements())
        for s in (a,b):
            matched &= s["passed"]>0 and s["exit"]==(101 if s["failed"] else 0)
        matched &= all(a.get(k)==b.get(k) for k in ("passed","failed","ignored","cases_failed","nested"))
    report["package_parity"]=matched
    report["rung3_passed"]=matched and all(linked[n]["exit"]==0 for n in ("exact-session","exact-session-host-engine"))
    return matched
