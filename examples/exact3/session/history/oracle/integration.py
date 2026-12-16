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


def probes(work,ws,run,section):
    log=(work/"linked-exact-session.log").read_text()
    exe=Path(re.search(r"Running unittests src/lib.rs \(([^)]+)\)",log)[1])
    if not exe.is_absolute(): exe=ws/exe
    passed=set(re.findall(r"^test ([\w:]+) \.\.\. ok$",log,re.M))
    required=set(re.findall(r"k::(ses_\w+)\(", "".join(p.read_text() for p in Path("oracle/adapter").glob("*.rs"))))
    hits=work/"exact-session-hits"
    rejected={}
    for name in sorted(required):
        cases={p.name for p in (hits/name).glob("*")} & passed
        for case in sorted(cases,key=lambda c:(not c.startswith("state::"),"caltrain" in c,len(c),c))[:3]:
            sentinel=work/"bypass"
            sentinel.unlink(missing_ok=True)
            os.environ.update(HISTORY_SKIP=name,HISTORY_SENTINEL=str(sentinel))
            try:
                child=run(exe,"--exact",case,cwd=ws/"session",allow=True,log=name+".log")
            finally:
                os.environ.pop("HISTORY_SKIP")
                os.environ.pop("HISTORY_SENTINEL")
            if child.returncode and sentinel.exists() and sentinel.read_text()==name:
                rejected[name]=case
                break
    section["bypass_rejected"]=rejected
    section["bypass_unconfirmed"]=sorted(required-rejected.keys())
    section["ok"] &= bool(required) and not section["bypass_unconfirmed"]
    print(len(rejected),"binding bypasses rejected",section["bypass_unconfirmed"],flush=True)


def dialogs(work,ws,run,section,linked):
    """The dialog tests are absent from a default Cargo test binary."""
    original=os.environ.get("RUSTFLAGS")
    saved=os.environ["CARGO_TARGET_DIR"]
    os.environ["RUSTFLAGS"]=((original or "")+" --cfg exact_native").strip()
    os.environ["CARGO_TARGET_DIR"]=str(work/"native-target")
    try:
        arm="linked" if linked else "stock"
        p=run("cargo","test","--offline","--locked","-p","exact-session","--lib",
              "state::tests::dialog_replay::","--","--test-threads=1",cwd=ws,allow=True,log=arm+"-dialogs.log")
        names=re.findall(r"^test state::tests::dialog_replay::(\w+) \.\.\. ok$",p.stdout,re.M)
        result=dict(rustflags=os.environ["RUSTFLAGS"],exit=p.returncode,passed=len(names),cases=names)
        if p.returncode or len(names)!=2:
            result["output"]=p.stdout[-3500:].replace(str(ws),"$TREE").replace(str(work),"$BUILD")
        section["dialogs"]=result
        section["ok"] &= len(names)==2 and not p.returncode
        print(arm,"dialogs",names,p.returncode,flush=True)
    finally:
        os.environ["CARGO_TARGET_DIR"]=saved
        if original is None: os.environ.pop("RUSTFLAGS",None)
        else: os.environ["RUSTFLAGS"]=original
