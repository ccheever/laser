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
    for step in ("dialogs","constructor_control"):
        def diagnostic(arm):
            r=arm.get(step,{})
            # Do not compare scratch paths, timing, or the thread id.
            errors=re.findall(r"^error\[.*|^expected .*publication$|dialog_replay_tests.rs:\d+:\d+",
                              r.get("output",""),re.M)
            return (r.get("exit"),r.get("cases"),errors)
        assert diagnostic(a)==diagnostic(b),(step,diagnostic(a),diagnostic(b))
    from audit import record_text
    left,right=record_text(a),record_text(b)
    assert left==right,"first notes record diverged from stock"
    if left is not None:
        fixture=Path(os.environ["RUST_TREE"])/"session/tests/record/notes.txt"
        b["notes_record"]=dict(characters=len(right),first_difference=next(
            (i for i,(x,y) in enumerate(zip(fixture.read_text().splitlines(),left.splitlines()),1) if x!=y),
            None))
    b["ok"]=b["ok"] and a["ok"] and all(b[p]["matches_stock"] and b[p]["bindings"]
        for p in ["exact-session","exact-session-host-engine"])


def probes(work,ws,run,section):
    hits=work/"exact-session-hits"
    src=ws/"session/src/record.rs"
    original=src.read_text()
    os.environ["HISTORY_HITS"]=str(hits)
    try:
        src.write_text(original+"\n"+Path("oracle/short.rs").read_text()+"\n"+Path("oracle/adapter/probe.rs").read_text())
        probe=run("cargo","test","--offline","--locked","-p","exact-session","--lib",
                  "state::record::probe::history_binding_probe","--","--exact",cwd=ws,log="probe.log")
        assert "1 passed" in probe.stdout
    finally:
        src.write_text(original)
        os.environ.pop("HISTORY_HITS")
    log=probe.stdout+"\n"+(work/"linked-exact-session.log").read_text()
    exe=Path(re.search(r"Running unittests src/lib.rs \(([^)]+)\)",log)[1])
    if not exe.is_absolute(): exe=ws/exe
    passed=set(re.findall(r"^test ([\w:]+) \.\.\. ok$",log,re.M))
    import gates
    required=gates.required()
    rejected={}
    for name in sorted(required):
        cases={p.name for p in (hits/name).glob("*")} & passed
        for case in sorted(cases,key=lambda c:("::probe::" in c,not c.startswith("state::"),"caltrain" in c,len(c),c))[:3]:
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


def dialog_control(work,ws,run,section,linked):
    # The pin's second cfg-only test refers to a retired constructor.
    # Keep both test functions unchanged and the original failure in the gate.
    if "cannot find type `Interim`" not in section["dialogs"].get("output",""):
        return
    src=ws/"session/src/state.rs"
    original=src.read_text()
    arm="linked" if linked else "stock"
    failed=(work/(arm+"-dialogs.log"))
    failed.replace(work/(arm+"-dialogs-original.log"))
    supplement={"ok":True}
    try:
        src.write_text(original+"""
#[cfg(test)]
struct Interim;
#[cfg(test)]
impl Interim {
    fn new(app: &std::path::Path, session: u64) -> Result<exact_core_engine::CoreEngine, String> {
        exact_core_engine::CoreEngine::from_app(app, session)
    }
}
""")
        dialogs(work,ws,run,supplement,linked)
        section["constructor_control"]=supplement["dialogs"]
        failed.replace(work/(arm+"-constructor.log"))
    finally:
        src.write_text(original)
        (work/(arm+"-dialogs-original.log")).replace(failed)


def individual(work,ws,run,section):
    """Attribute worker and subprocess calls by giving each case its own directory."""
    log=(work/"linked-exact-session.log").read_text()
    observed=section["individual"]={}
    for file,cases in section["exact-session"]["assigned"].items():
        if file.endswith("dialog_replay_tests.rs"):
            continue
        target=file.split("session/",1)[1] if "/tests/" in file else "unittests src/lib.rs"
        exe=Path(re.search(r"Running "+re.escape(target)+r" \(([^)]+)\)",log)[1])
        if not exe.is_absolute(): exe=ws/exe
        for name,expected in cases.items():
            case=re.search(r"^test ((?:\w+::)*"+name+r") \.\.\. (?:ok|FAILED)$",log,re.M)[1]
            folder=work/"by-case"/name
            if folder.exists(): shutil.rmtree(folder)
            folder.mkdir(parents=True)
            os.environ["HISTORY_HITS"]=str(folder)
            try:
                p=run(exe,"--exact",case,cwd=ws/"session",allow=True,log=name+".log")
            finally:
                os.environ.pop("HISTORY_HITS")
            result=re.search(r"^test "+case+r" \.\.\. (ok|FAILED)$",p.stdout,re.M)
            result=result[1] if result else "unconfirmed"
            bindings=sorted(f.name for f in folder.iterdir())
            item=dict(result=result,exit=p.returncode,bindings=bindings)
            if expected!=result or (expected=="ok" and p.returncode):
                item["output"]=p.stdout[-1500:].replace(str(work),"$BUILD")
                section["ok"]=False
            observed[name]=item
            print(case,result,len(bindings),flush=True)
