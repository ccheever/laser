"""Build the CLI before the unmodified tests snapshot its executable."""
from pathlib import Path
import collections, hashlib, json, os, re, runpy, shutil, subprocess
from shlex import join
from adapter.install import install
from walks import observe
import hosts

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
    runpy.run_path("oracle/typescript.py")["configure"](env,tree)
    side="linked" if library else "stock"
    result=dict(browser=runpy.run_path("oracle/browser.py")["browser"](tree))
    if library: install(tree,library)
    assert inventory(src)==inventory(tree)
    result["test_digest"]=hashlib.sha256(json.dumps(inventory(tree),sort_keys=True).encode()).hexdigest()
    totals=runpy.run_path("oracle/counts.py")["totals"]
    def cargo(name,verb,*opts):
        cmd=["cargo",verb,"--offline","--locked",*opts]
        print(tree.name,join(cmd),flush=True)
        p=subprocess.run(cmd,cwd=tree,env=env,capture_output=True,text=True)
        (target/(side+"-"+name+".log")).write_text(p.stdout+p.stderr)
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
    if os.environ.get("SES_CLI_WEB")=="1":
        import web
        web.record(target,side)
    result["hourly_hosts"]=hosts.hourly(tree,target,hosts.binary(tree,env),target/"debug/exact")
    captures=observe(tree,env,target)
    for name in ("notes_cli","interfaces_cli"):
        record=captures[name]
        result[name]=dict(command=f"{name} --include-ignored --test-threads=1",exit=record["exit"],
            passed=len(record["passed"]),failed=len(record["failed"]),cases_failed=record["failed"],ignored=0,
            output=record["output"],observed=len(record["rows"]))
    return result,{name:r["rows"] for name,r in captures.items()}

def compare(report,src,target,work,capture=False):
    scratch=target/"commands_workspace"
    stock,before=packages(src,scratch,target)
    os.link(target/"debug/exact",work/"stock-exact")
    report["stock"]=stock
    linked,after=packages(src,scratch,target,work)
    os.link(target/"debug/exact",work/"linked-exact")
    report["rung3"]=linked
    hosts.compare(stock["hourly_hosts"],linked["hourly_hosts"])
    matched=stock["test_digest"]==linked["test_digest"]
    for name in ("exact-session","exact-session-host-engine","notes_cli","interfaces_cli"):
        a,b=stock[name],linked[name]
        diff=collections.Counter(b["cases_failed"])-collections.Counter(a["cases_failed"])
        b["new_failures"]=sorted(diff.elements())
        for s in (a,b):
            matched &= s["passed"]>0 and s["exit"]==(101 if s["failed"] else 0)
        matched &= all(a.get(k)==b.get(k) for k in ("passed","failed","ignored","cases_failed","nested"))
    report["package_parity"]=matched
    report["rung3_passed"]=matched and all(linked[n]["exit"]==0 for n in ("exact-session","exact-session-host-engine"))
    return compare_walks(report,before,after,target,capture) and matched


def publication(rows):
    # walk.rs starts the long wait and the failed answer concurrently.
    # The answer publishes turn ten, and both results must observe it.
    # Order only this adjacent pair by publication, keeping both rows.
    wait=["wait","error","--shows","The note couldn't be saved.","--within","20000","--json"]
    answer=["answer","4","--failed","offline","--json"]
    ordered=list(rows)
    starts=[]
    for i,row in enumerate(rows):
        if row[0]!=wait:
            continue
        if i and rows[i-1][0]==answer:
            j=i-1
        else:
            j=i+1
            assert j<len(rows) and rows[j][0]==answer
            ordered[i],ordered[j]=ordered[j],ordered[i]
        assert rows[i][1:4]==rows[j][1:4]==["pass","10",[]]
        starts.append("wait" if i<j else "answer")
    assert len(starts)==6
    return ordered,starts


def compare_walks(report,before,after,target,capture=False):
    matched=True
    report["walks"]={}
    for name in before:
        def encode(rows):
            return "".join(json.dumps(r,separators=(",",":"))+"\n" for r in rows)
        frozen=Path("oracle",name+".jsonl")
        a,b=encode(before[name]),encode(after[name])
        for kind,data in (("stock",a),("linked",b)):
            (target/(kind+"-"+name+".jsonl")).write_text(data)
        if name=="notes_cli":
            first,start=publication(before[name])
            second,other=publication(after[name])
            report["concurrent_first"]=dict(stock=start,linked=other)
            a,b=encode(first),encode(second)
        if capture: frozen.write_text(a)
        ok=frozen.read_text()==a==b
        report["walks"][name]=dict(rows=len(before[name]),matches=ok,sha256=hashlib.sha256(a.encode()).hexdigest())
        print(name,"matches",ok,flush=True)
        matched &= ok
    return matched
