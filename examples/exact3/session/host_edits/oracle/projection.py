"""Compare reference and adapted behavior in the same Cargo workspace."""
import json
import os
from pathlib import Path
import re
import platform
import runpy
import shutil
import subprocess
import sys

from measure import measure


def totals(text):
    # A failed fixture can print a failed child and grandchild inside
    # its own failure. Pair each summary with the adjacent list of names.
    def counts():
        return dict(passed=0,failed=0,ignored=0,cases_failed=[])
    parent,nested=counts(),counts()
    summaries=re.findall(r"^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; "
                         r"\d+ measured; (\d+) filtered out;",text,re.M)
    for passed,failed,ignored,filtered in summaries:
        dest=nested if int(filtered) else parent
        dest["passed"]+=int(passed)
        dest["failed"]+=int(failed)
        dest["ignored"]+=int(ignored)
    lists=re.findall(r"^failures:\n((?:    [^\n]+\n)+)\ntest result: FAILED\. \d+ passed; "
                     r"(\d+) failed; \d+ ignored; \d+ measured; (\d+) filtered out;",text,re.M)
    for cases,failed,filtered in lists:
        dest=nested if int(filtered) else parent
        assert len(cases.splitlines())==int(failed)
        dest["cases_failed"].extend(name.strip() for name in cases.splitlines())
    for dest in (parent,nested):
        assert len(dest["cases_failed"])==dest["failed"]
        dest["cases_failed"].sort()
    if nested["passed"] or nested["failed"]:
        parent["nested"]=nested
    return parent


def scratch(tree):
    src=Path(os.environ["RUST_TREE"])
    if tree.exists():
        assert tree.name=="host_tree" and not tree.is_symlink() and tree.resolve()!=src.resolve()
        shutil.rmtree(tree)
    shutil.copytree(src,tree,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
    return runpy.run_path("../checks/oracle/adapter/browser.py")["browser"](tree)


def select_env(target):
    temp=target.parent/"he"
    # Darwin allows 103 bytes, including the server's staging directory.
    # Keep transient sockets within this lane even on a long checkout path.
    lane=os.environ.get("LANE_ROOT")
    if sys.platform=="darwin" and lane and Path(lane) in target.parents and len(os.fsencode(temp))>48:
        temp=Path(lane)
    temp.mkdir(exist_ok=True)
    os.environ.update(TMPDIR=str(temp),CARGO_NET_OFFLINE="true",CARGO_PROFILE_DEV_DEBUG="0",
                      CARGO_PROFILE_TEST_DEBUG="0")
    # Some package fixtures hard-code a global temporary directory.
    # Restrict the unfiltered tests to the lane even for those paths.
    if sys.platform=="darwin" and lane and Path(lane) in target.parents:
        runner=target/"host_k"/"tests.sb"
        runner.write_text('(version 1)(allow default)(deny file-write* (require-not '
            '(require-any (subpath '+json.dumps(str(Path(lane).resolve()))+') (subpath "/dev"))))')
    os.environ.pop("RUST_TEST_THREADS",None)
    os.environ.pop("EXACT_VERIFY_TEST_BINARY",None)
    os.environ.pop("EXACT_SESSION_TEST_PREBUILT",None)
    runpy.run_path("../oracle/typescript.py")["configure"](os.environ,temp)


def cargo(tree,report,label,*args,filtered=False):
    cmd=["cargo",args[0],"--offline","--locked",*args[1:]]
    env=os.environ.copy()
    runner=tree.parent/"host_k"/"tests.sb"
    # Only the unfiltered package includes the hard-coded /tmp fixtures.
    # sandbox-exec also prevents the host lease check from invoking ps.
    fenced=label=="session" and sys.platform=="darwin" and runner.exists()
    if fenced:
        arch={"arm64":"AARCH64","x86_64":"X86_64"}[platform.machine()]
        env[f"CARGO_TARGET_{arch}_APPLE_DARWIN_RUNNER"]="sandbox-exec -f "+str(runner)
    p=subprocess.run(cmd,cwd=tree,text=True,capture_output=True,env=env)
    (tree.parent/"host_k"/(label+".log")).write_text(p.stdout+p.stderr)
    row={"command":" ".join(cmd),"exit":p.returncode}
    if fenced:
        row["runner"]="sandbox-exec -f $TARGET/host_k/tests.sb (lane writes only)"
    report[label]=row
    if args[0]=="test":
        if filtered:
            cases=re.findall(r"^test (hosts::(?:style|undo)::tests::\S+) \.\.\. (ok|FAILED|ignored)",p.stdout,re.M)
            row["passed"]=sum(x[1]=="ok" for x in cases)
            row["failed"]=sum(x[1]=="FAILED" for x in cases)
            row["ignored"]=sum(x[1]=="ignored" for x in cases)
            row["cases"]=dict(cases)
        else:
            row.update(totals(p.stdout))
    if p.returncode:
        count=r"\d+" if filtered else "0"
        parts=re.findall(r"\nfailures:\n.*?test result: FAILED[^\n]*; "+count+r" filtered out;[^\n]*",p.stdout,re.S)
        out="\n".join(parts) or (p.stdout+p.stderr)[-4000:]
        row["output"]=out.replace(str(tree),"$TREE").replace(str(tree.parent),"$TARGET").replace(
            os.environ["TMPDIR"],"$TMP").replace(str(Path.home()),"$HOME")
    print(label,p.returncode,row.get("passed"),row.get("failed"),flush=True)
    if p.returncode and not row.get("failed"):
        print(row["output"][-2500:],flush=True)
    return row


def packages(tree,report,save):
    session=["test","--no-fail-fast","-p","exact-session"]
    cargo(tree,report,"assigned",*session,"--lib","--","hosts::style::tests::",
          "hosts::undo::tests::","--test-threads=1",filtered=True)
    save()
    cargo(tree,report,"chromium",*session,"--lib","--","hosts::undo::tests::",
          "--ignored","--test-threads=1",filtered=True)
    save()
    cargo(tree,report,"dependent","test","--no-fail-fast","-p","exact-session-host-engine",
          "--","--test-threads=1")
    save()
    cli=cargo(tree,report,"cli","build","-p","exact-cli","--bins")
    save()
    os.environ.pop("EXACT_SESSION_TEST_PREBUILT",None)
    if not cli["exit"]:
        os.environ["EXACT_SESSION_TEST_PREBUILT"]="1"
    cargo(tree,report,"session",*session,"--","--test-threads=1")


def compare(tree,dest,run):
    carrier=measure(tree,dest,run)
    for name in ("style.json","undo.json"):
        actual=json.loads((dest/name).read_text())
        expected=json.loads(Path("oracle",name).read_text())
        if actual!=expected:
            raise AssertionError((name,[(a,b) for a,b in zip(actual,expected) if a!=b][:2]))
    assert len(carrier)==9
    return dict({n:len(json.loads((dest/(n+".json")).read_text())) for n in ("style","undo")},
                controlled=carrier)
