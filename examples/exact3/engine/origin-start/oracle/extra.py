"""Run all four Linux hourly account inputs even on hosts without strace.

The parser and the child workloads have no Linux dependency. Their parent
counts syscalls with strace, which is separate evidence and Linux-only.
"""
import json
import os
import platform
import shutil
import re
import subprocess
import tempfile
from pathlib import Path

import integrate

S = Path(os.environ["S"])
tree = S/"tree"
crate = tree/"engine/origin-start"
tests = crate/"tests"
cargo = ["cargo","test","--locked","--offline","-p","exact-origin-start"]
work = "accounts::work::"
parser = work+"trace_resolves_failed_and_directory_opens_separately_from_listings"
child = work+"opening_an_account_does_constant_name_work"


def exercise():
    command=cargo+["--test","cost_inputs","--no-run","--message-format=json"]
    result=subprocess.check_output(command,cwd=tree,text=True)
    binaries=[item["executable"] for item in map(json.loads,result.splitlines())
              if item.get("executable") and item["target"]["name"]=="cost_inputs"]
    binary,=binaries
    passed=[]
    def run(name,env,flags=()):
        result=subprocess.check_output([binary,"--exact",name,*flags],env=env,text=True)
        assert f"test {name} ... ok" in result, result
        passed.append(name)
    run(parser,os.environ)
    cases=[]
    for siblings,seed in [(8,None),(64,None),(8,"list"),(64,"drafts")]:
        with tempfile.TemporaryDirectory(dir=S) as td:
            root=Path(td).resolve()
            accounts=root/"Accounts"
            accounts.mkdir()
            for i in range(siblings):
                (accounts/f"{i:064x}").mkdir()
                (accounts/f".exact-ancestor-marker-{i}.stage").write_bytes(b"draft")
            env=dict(os.environ,EXACT_ACCOUNT_COST_ROOT=str(root))
            env.pop("EXACT_ACCOUNT_COST_SCAN",None)
            if seed: env["EXACT_ACCOUNT_COST_SCAN"]=seed
            run(child,env,["--ignored"])
            cases.append([siblings,seed])
    return dict(command=" ".join(command),parser=parser,workload=child,inputs=cases,passed=len(passed))


def main():
    trace="unavailable on this host"
    if platform.system()=="Linux" and shutil.which("strace"):
        cmd=cargo+["--test","start","--","--ignored",work]
        result=subprocess.check_output(cmd,cwd=tree,text=True)
        names=re.findall(r"^test (\S+) \.\.\. ok$",result,re.M)
        assert child in names and len(names)>1,result
        trace=dict(command=" ".join(cmd),passed=len(names),tests=names)
    # The copied module has only the platform cfg removed. Leave the original
    # sources, ignores and all assertions intact.
    probe=tests/"cost_inputs.rs"
    fixture=(tests/"start/accounts.rs").read_text()
    guard='#[cfg(target_os = "linux")]'
    assert fixture.count(guard)==1
    probe.write_text('#[path="start/support.rs"] mod support;\nmod accounts {\n'+
                     fixture.replace(guard,'')+'\n}\n')
    try:
        (crate/"build.rs").unlink()
        for p in (crate/"src").glob("*.rs"): p.unlink()
        for p in (Path(os.environ["RUST_TREE"])/"engine/origin-start/src").glob("*.rs"):
            shutil.copyfile(p,crate/"src"/p.name)
        original=exercise()
        integrate.install(tree,S)
        adapter=exercise()
        assert original==adapter
        data=dict(rust=original,adapter=adapter,syscall_counts=trace)
        print(json.dumps(data))
        (S/"extra.json").write_text(json.dumps(data))
        evidence=S/"evidence.json"
        result=json.loads(evidence.read_text())
        result["account_workloads"]=data
        evidence.write_text(json.dumps(result,indent=2)+"\n")
    finally:
        probe.unlink()


main()
