"""Apply an overlay to a private workspace, retain every test failure and compare names."""
import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path
from hashlib import sha256
from .install import install
from .counts import totals
from .browser import browser
from .tools import configure

def counts(stdout,filtered=False):
    if not filtered:
        report=totals(stdout)
        report["failed_names"]=report.pop("cases_failed")
        return report
    rows=re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;",stdout)
    report=dict(zip(["passed","failed","ignored"],map(sum,zip(*[map(int,r) for r in rows]))))
    report["failed_names"]=sorted(re.findall(r"^test (.+?) \.\.\. FAILED$",stdout,re.M))
    return report

def complete_events(events):
    inputs = Path("oracle/public.rs").read_text()
    def values(name):
        return re.search(r"for "+name+r" in \[(.*?)\]", inputs)[1].split(",")
    expected = ["owner"] + ["wake"] * len(values("op")) + ["failed", "pending"] * len(values("ticket"))
    return [row.split()[0] for row in events] == expected


def compare_suites(evidence):
    """Require complete, matching parent and child results on both sides."""
    stock, linked = evidence["stock"], evidence["rung3"]
    same = bool(stock) and stock.keys() == linked.keys()
    for name, run in linked.items():
        control = stock[name]
        if name == "public":
            run["matches"] = complete_events(run["events"]) and run["events"] == control["events"]
            same &= run["matches"] and run["exit"] == control["exit"] == 0
            continue
        if name == "cli":
            same &= run["exit"] == control["exit"] == 0
            continue
        a, b = control["failed_names"], run["failed_names"]
        run.update(only_in_stock=sorted(set(a)-set(b)), only_with_k=sorted(set(b)-set(a)))
        for result in (control, run):
            same &= ("count_error" not in result and result.get("failed") == len(result["failed_names"])
                     and result.get("passed", 0) + result.get("failed", 0) > 0
                     and result["exit"] == (101 if result.get("failed") else 0))
        for key in ("passed", "failed", "ignored", "failed_names", "nested"):
            same &= control.get(key) == run.get(key)
    evidence["matches_stock"] = same
    return same


def integrated(original,build,evidence):
    target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
    workspace=target/"carrier_oracle"
    temp=target.parent/"ct"
    temp.mkdir(parents=True,exist_ok=True)
    os.environ.update(TMPDIR=str(temp),CARGO_NET_OFFLINE="true",EXACT_SESSION_TEST_PREBUILT="1")
    os.environ.pop("RUST_TEST_THREADS",None)
    if workspace.exists():
        shutil.rmtree(workspace)
    shutil.copytree(original,workspace,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
    evidence["browser"]=browser(workspace)
    evidence["typescript"]=configure(build)
    # Restrict the hard-coded OS temporary paths used by some upstream cases.
    # Tests and fixtures remain byte-for-byte intact. Record permission failures.
    if os.environ.get("LANE_ROOT") and platform.system()=="Darwin":
        lane=Path(os.environ["LANE_ROOT"]).resolve()
        launcher=build/"guard"
        launcher.write_text('''#!/usr/bin/env bash
source "$LANE_ROOT/lane-env.sh"
exec /usr/bin/sandbox-exec -f "$CARRIER_PROFILE" "$@"
''')
        launcher.chmod(0o755)
        profile=build/"lane.sb"
        profile.write_text(f'(version 1) (allow default) (deny file-write*) (allow file-write* (subpath "{lane}") (literal "/dev/null")) (deny network-outbound (remote ip)) (deny network-bind (local ip))\n')
        os.environ["CARRIER_PROFILE"]=str(profile)
        arch=subprocess.check_output(["rustc","-vV"],text=True).split("host: ")[1].split()[0]
        os.environ["CARGO_TARGET_"+arch.upper().replace("-","_")+"_RUNNER"]=str(launcher)

    def save():
        Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
    def execute(phase,name,verb,*argv):
        cmd=["cargo",verb,"--offline","--locked",*argv]
        print(phase," ".join(cmd),flush=True)
        log=build/(phase+"_"+name+".log")
        with log.open("w") as f:
            rc=subprocess.call(cmd,stdout=f,stderr=subprocess.STDOUT,cwd=workspace)
        text=log.read_text(errors="replace")
        try:
            result=counts(text,"--ignored" in argv) if verb=="test" else {}
        except AssertionError:
            # Finish the other packages but never accept a miscount.
            result={"count_error":"unmatched nested test results","failed_names":[]}
        result.update(command=" ".join(cmd),exit=rc)
        result["carrier_cases"]=re.findall(r"^test ((?:carried::tests|calls_tests|.*captured_calls_tests)::.+?) \.\.\. ok$",text,re.M)
        if rc or "count_error" in result:
            detail=text[text.index("\nfailures:\n"):] if "\nfailures:\n" in text else text[-4500:]
            result["output"]=detail.replace(str(target.parent),"$SCRATCH").replace(str(original),"$RUST_TREE")
        evidence.setdefault(phase,{})[name]=result
        save()
        print(name,rc,{k:result[k] for k in ("passed","failed","ignored") if k in result},flush=True)
        return result

    examples=workspace/"session/examples"
    examples.mkdir(exist_ok=True)
    shutil.copyfile("oracle/public.rs",examples/"ses_carrier_public.rs")
    tests=["session/src/"+n+"_tests.rs" for n in ("carried","calls","captured_calls")]
    tests+=["session/tests/calls_cli.rs","engine/js-carrier/tests/module_only.rs"]
    digests={p:sha256((original/p).read_bytes()).hexdigest() for p in tests}
    evidence["unmodified_tests"]=digests
    success=True
    for phase in ["stock","rung3"]:
        if phase=="rung3":
            install(workspace,build)
        for name, digest in digests.items():
            assert sha256((workspace/name).read_bytes()).hexdigest()==digest, name
        public=execute(phase,"public","run","--quiet","-p","exact-session","--example","ses_carrier_public")
        events=[row for row in (build/(phase+"_public.log")).read_text().splitlines()
                if row.startswith(("owner ","wake ","failed ","pending "))]
        public.update(events=events)
        success &= public["exit"]==0 and complete_events(events)
        if phase=="rung3":
            public["matches"]=events==evidence["stock"]["public"]["events"]
            success &= public["matches"]
        cli=execute(phase,"cli","build","-p","exact-cli","--bins")
        success &= cli["exit"]==0
        for package in ("exact-session","exact-session-host-engine","exact-engine-js-carrier"):
            result=execute(phase,package,"test","--no-fail-fast","-p",package,"--","--test-threads=1")
            success &= result["exit"]==0 and result.get("passed",0)>0
        for group,args in [("caltrain",["--no-fail-fast","--lib","--test","calls_cli","--","--ignored","caltrain_"]),
                           ("hourly",["--test","calls_cli","--","--ignored","hourly_the_built_carrier_reaches_home"])]:
            result=execute(phase,group,"test","-p","exact-session",*args)
            success &= result["exit"]==0 and result.get("passed",0)>0
    same=compare_suites(evidence)
    evidence["integrated"]=success and same
    save()
    return same
