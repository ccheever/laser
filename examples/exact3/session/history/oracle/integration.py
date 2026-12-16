"""Retain full-target failures even when the stock control fails identically."""
import os, re, shutil
from pathlib import Path
from counts import totals
from adapter import install
from browser import browser


def suite(work,ws,run,section,linked):
    arm = "linked" if linked else "stock"
    if linked:
        install(ws,work/"abi")
    os.environ.pop("RUST_TEST_THREADS",None)
    os.environ.pop("EXACT_BLESS",None)
    os.environ["EXACT_SESSION_TEST_PREBUILT"]="1"
    section["browser"]=browser(ws)
    run("cargo","build","--offline","--locked","--bins","-p","exact-cli",cwd=ws,log=arm+"-cli.log")
    for pkg in ["exact-session","exact-session-host-engine"]:
        hits=work/(pkg+"-hits")
        if linked:
            if hits.exists():
                shutil.rmtree(hits)
            hits.mkdir()
            os.environ["HISTORY_HITS"]=str(hits)
        p=run("cargo","test","--offline","--locked","--no-fail-fast","-p",pkg,"--","--test-threads=1",
              cwd=ws,allow=True,log=arm+"-"+pkg+".log")
        r=totals(p.stdout)
        assert r["passed"] and "could not compile" not in p.stdout,p.stdout[-2000:]
        section[pkg]=r
        r["exit"]=p.returncode
        if linked:
            r["bindings"]=sorted(x.name for x in hits.iterdir())
            os.environ.pop("HISTORY_HITS")
        if pkg=="exact-session":
            r["assigned"]={}
            for line in Path("coverage.csv").read_text().splitlines()[1:]:
                path,_,kind,*_=line.split(",")
                if kind!="test": continue
                names=re.findall(r"^#\[test\]\nfn (\w+)\(", (ws/path).read_text(),re.M)
                cases={}
                for name in names:
                    result=re.findall(r"^test (?:\w+::)*"+name+r" \.\.\. (ok|FAILED|ignored)",p.stdout,re.M)
                    cases[name]=result[0] if len(result)==1 else "unconfirmed"
                assert cases,path
                r["assigned"][path]=cases
        if p.returncode:
            detail="\n".join(re.findall(r"\nfailures:\n.*?test result: FAILED[^\n]*",p.stdout,re.S))
            r["output"]=(detail or p.stdout[-3500:]).replace(str(ws),"$TREE").replace(os.environ["TMPDIR"],"$TMPDIR")
        print(arm,pkg,r["passed"],r["failed"],r["ignored"],r["cases_failed"],flush=True)
    section["ok"]=all(not section[p]["exit"] for p in ["exact-session","exact-session-host-engine"])


def compare(report):
    a,b=report["stock"],report["rung3"]
    for p in ["exact-session","exact-session-host-engine"]:
        b[p]["matches_stock"]=all(b[p].get(k)==a[p].get(k) for k in
            ["passed","failed","ignored","cases_failed","assigned"])
    b["ok"]=b["ok"] and a["ok"] and all(b[p]["matches_stock"] and b[p]["bindings"]
        for p in ["exact-session","exact-session-host-engine"])
