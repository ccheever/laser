"""Run unmodified packages, retaining the stock failures as well as adapter failures."""
from pathlib import Path
import os
import hashlib
import re
import shutil
from adapter.install import install
from browser import browser
from counts import totals
from typescript import configure

packages=("exact-session","exact-session-host-engine")
targets=("descriptors","engine_client","isolation","leases","lifecycle")


def prepare(tree,target):
    work=target/"transport_tree"
    if work.exists():
        shutil.rmtree(work)
    shutil.copytree(tree,work,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
    examples=work/"session/examples"
    examples.mkdir(exist_ok=True)
    for name in ("lines","paths","generated"):
        shutil.copyfile("oracle/"+name+".rs",examples/("transport_"+name+".rs"))
    return work


def linked(run,work,section):
    for name,suffix in (("lines","jsonl"),("paths","txt")):
        result=run("cargo","run","--offline","--locked","-p","exact-session",
                   "--example","transport_"+name,cwd=work).stdout
        path=Path(f"oracle/{name}.{suffix}")
        assert result==path.read_text(),name+" oracle differs"
        section["linked_"+name]=len(result.splitlines())
        print(name,section["linked_"+name],"linked rows matched",flush=True)


def generated_client(run,work,dest,section,adapted):
    import hashlib
    label="linked" if adapted else "stock"
    path=dest/(label+"_client.bin")
    out=run("cargo","run","--offline","--locked","-p","exact-session",
            "--example","transport_generated","--",path,cwd=work)
    n=int(out.stdout)
    assert n>=1000000
    digest=hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda:f.read(1<<20),b""):
            digest.update(chunk)
    section["generated_client"]=dict(calls=n,bytes=path.stat().st_size,sha256=digest.hexdigest())
    print(label,section["generated_client"],flush=True)
    if adapted:
        with path.open("rb") as actual, (dest/"stock_client.bin").open("rb") as original:
            while True:
                offset=actual.tell()
                a=actual.read(1<<20)
                b=original.read(1<<20)
                if a!=b:
                    i=next((i for i,(x,y) in enumerate(zip(a,b)) if x!=y),min(len(a),len(b)))
                    raise AssertionError(f"client transcript at byte {offset+i} expected {b[i:i+48]!r}, got {a[i:i+48]!r}")
                if not a: break


def integration(run,work,dest,section,adapted):
    if adapted: install(work,dest)
    section["browser"]=browser(work)
    env=os.environ
    env["EXACT_SESSION_TEST_PREBUILT"]="1"
    env.pop("RUST_TEST_THREADS",None)
    env.pop("EXACT_VERIFY_TEST_BINARY",None)
    linked(run,work,section)
    generated_client(run,work,dest,section,adapted)
    if not adapted:
        from adapter.probe import probe
        section["binding_faults"]=probe(run,work,dest.parent,dest)
    run("cargo","build","--offline","--locked","-p","exact-cli","--bins",cwd=work)
    def suite(label,package,args,flags):
        p=run("cargo","test","--offline","--locked","--no-fail-fast","-p",package,*args,
              "--","--test-threads=1",*flags,cwd=work,check=False)
        out=p.stdout
        log=dest/(("linked_" if adapted else "stock_")+label+".log")
        log.write_text(out+"\n"+p.stderr)
        stats=totals(out,selected="--ignored" in flags)
        stats["exit"]=p.returncode
        # Include duplicates, ignored tests and nested libtest output. Two
        # equally sized but different suites must not satisfy the control.
        cases=sorted(re.findall(r"^test (.*?) \.\.\. (ok|FAILED|ignored)\b",out,re.M))
        assert cases, (label,p.stderr[-800:])
        stats["case_results_sha256"]=hashlib.sha256(repr(cases).encode()).hexdigest()
        if p.returncode:
            detail="\n".join(re.findall(r"\nfailures:\n.*?test result: FAILED[^\n]*",out,re.S))
            stats["output"]=(detail or (p.stdout+p.stderr)[-4500:]).replace(str(work),"$TREE").replace(
                env["TMPDIR"],"$TMP").replace(str(dest.parent),"$TARGET")
        section[label]=stats
        print(label,{k:v for k,v in stats.items() if k!="output"},flush=True)
        return bool(stats["passed"] and p.returncode==0)
    good=[]
    for pkg in packages:
        good.append(suite(pkg,pkg,[],[]))
    opts=[part for name in targets for part in ("--test",name)]
    good.append(suite("transport",packages[0],opts,[]))
    good.append(suite("leases_ignored",packages[0],["--test","leases"],["--ignored"]))
    section["ok"]=all(good)


def compare(report):
    """Gate the differential independently of the unfiltered rung-3 verdict."""
    ok=True
    for name in (*packages,"transport","leases_ignored"):
        stock=report["stock"][name]
        linked=report["rung3"][name]
        linked["only_with_k"]=sorted(set(linked["cases_failed"])-set(stock["cases_failed"]))
        linked["only_in_stock"]=sorted(set(stock["cases_failed"])-set(linked["cases_failed"]))
        expected_exit=101 if stock["failed"] else 0
        # Only the unfiltered session suite may contain baseline failures.
        ok &= stock["passed"]>0 and (name==packages[0] or stock["failed"]==0)
        ok &= stock["exit"]==linked["exit"]==expected_exit
        ok &= stock["failed"]==len(stock["cases_failed"])
        ok &= all(stock.get(k)==linked.get(k) for k in
                  ("passed","failed","ignored","cases_failed","nested","case_results_sha256"))
        ok &= bool(stock["case_results_sha256"])
    return ok


def check_gate(report):
    """Make sure equal counts cannot hide a new failure or a missing case."""
    from copy import deepcopy
    changed=deepcopy(report)
    session=changed["rung3"][packages[0]]
    session["cases_failed"]=["substituted"]+session["cases_failed"][1:]
    assert not compare(changed)
    changed=deepcopy(report)
    changed["rung3"][packages[0]]["case_results_sha256"]="different"
    assert not compare(changed)
    changed=deepcopy(report)
    changed["stock"][packages[0]]["exit"]=1
    assert not compare(changed)
    for name in (*packages[1:],"transport","leases_ignored"):
        changed=deepcopy(report)
        for side in ("stock","rung3"):
            changed[side][name].update(failed=1,cases_failed=["both"],exit=101)
        assert not compare(changed)
    return 3+len(packages[1:])+2
