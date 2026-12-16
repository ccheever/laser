"""Run the unchanged assigned tests and the dependent from Cargo's warmed graph."""
from pathlib import Path
import json
import os
import re
import subprocess
import sys

from relink import deps,link
from projection import select_env
from live import reset
from adapter.install import install
import run as driver


def test(binary,cwd,args):
    cmd=[binary,*args,"--test-threads=1"]
    p=subprocess.run(cmd,cwd=cwd,capture_output=True,text=True)
    summaries=re.findall(r"^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; \d+ measured; (\d+) filtered out;",p.stdout,re.M)
    assert summaries,p.stderr[-1000:]
    passed,failed,ignored,filtered=map(int,summaries[-1])
    result=dict(passed=passed,failed=failed,ignored=ignored,filtered=filtered,exit=p.returncode,
                command=" ".join(map(str,cmd)).replace(str(driver.target),"$TARGET"))
    result["assigned"]=dict(re.findall(r"^test (hosts::(?:undo|style)::tests::\S+) \.\.\. (\w+)",p.stdout,re.M))
    if p.returncode:
        out=p.stdout[p.stdout.find("\nfailures:\n"):]
        result["output"]=out.replace(str(driver.target),"$TARGET").replace(os.environ["TMPDIR"],"$TMP")
    print(Path(binary).name,passed,failed,ignored,filtered,flush=True)
    return result


def dependent(tree,dest,run):
    root=tree/"session"
    args=deps(dest.parent)
    assert args
    rlib=dest/"libexact_session.rlib"
    env=dict(os.environ,CARGO_MANIFEST_DIR=str(root),CARGO_PKG_NAME="exact-session")
    extra=[]
    if (root/"ses_bindings").exists():
        extra=["--extern","ses_bindings="+str(dest/"libses_bindings.rlib"),"-L",str(dest),"-lstatic=session"]
    run("rustc","--crate-type=rlib","--edition=2021","--crate-name=exact_session",
        "src/lib.rs",*args,*extra,"-o",rlib,cwd=root,env=env)
    host=root/"host/engine"
    env.update(CARGO_MANIFEST_DIR=str(host),CARGO_PKG_NAME="exact-session-host-engine")
    binary=dest/"engine"
    allowed={"exact_diag","exact_scene","exact_engine_api","exact_session_host"}
    host_args=[]
    for i in range(0,len(args),2):
        if args[i]=="-L" or args[i+1].split("=")[0] in allowed:
            host_args.extend(args[i:i+2])
    run("rustc","--test","--edition=2021","--crate-name=exact_session_host_engine","src/lib.rs",
        *host_args,"--extern","exact_session="+str(rlib),"-L",dest,"-o",binary,cwd=host,env=env)
    return test(binary,host,[])


def main(methods):
    target,dest=driver.target,driver.dest
    select_env(target)
    tree=target/"host_tree"
    path=dest/"controls.json"
    checks=json.loads(path.read_text()) if path.exists() else {}
    def save():
        path.write_text(json.dumps(checks,indent=2)+"\n")
    for method in methods:
        reset(tree)
        if method=="linked":
            install(tree,dest)
        result=checks[method]={}
        driver.phase=result
        try:
            binary=link(tree,dest,driver.run,os.environ)
            assert binary
            filters=["hosts::style::tests::","hosts::undo::tests::"]
            result["assigned"]=test(binary,tree/"session",filters)
            result["chromium"]=test(binary,tree/"session",filters+["--ignored"])
            save()
            result["dependent"]=dependent(tree,dest,driver.run)
            save()
        finally:
            save()


if __name__=="__main__":
    main(sys.argv[1:])
