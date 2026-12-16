"""Run the linked CLI suites in serial and retain the real failing commands."""
from pathlib import Path
import os
import re
import shlex
import subprocess

from adapter.install import prepare

cases=["interfaces_cli","hosts_cli","build_why","build_why_standalone"]


def integrate(run,tree,dest,section):
    overlay=dest/"overlay"
    prepare(tree,overlay,dest,run)
    section["fixture"]="Rust support Scratch::new uses temp_dir. Four test sources match the pin."
    temp=Path(os.environ.get("TMPDIR",dest.parent.parent/"tmp"))
    temp.mkdir(exist_ok=True,parents=True)
    os.environ["TMPDIR"]=str(temp.resolve())
    opts=["--offline","--locked","--config","profile.dev.package.exact-session.codegen-units=199"]
    run("cargo","build",*opts,"-p","exact-cli","--bins",cwd=tree)
    def suite(label,package,args=(),flags=()):
        cmd=["cargo","test",*opts,"--no-fail-fast","-p",package,*args,"--","--test-threads=1",*flags]
        print(shlex.join(cmd),flush=True)
        p=subprocess.run(cmd,capture_output=True,cwd=tree,text=True)
        log=p.stdout+"\n"+p.stderr
        (dest/(label+".log")).write_text(log)
        totals=re.findall(r"^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;",p.stdout,re.M)
        row=dict(command=shlex.join(cmd),exit=p.returncode)
        for i,key in enumerate(("passed","failed","ignored")):
            row[key]=sum(int(t[i]) for t in totals)
        row["failures"]=re.findall(r"^test (\S+) \.\.\. FAILED$",p.stdout,re.M)
        if p.returncode:
            detail=p.stdout[p.stdout.find("failures:"):] if "failures:" in p.stdout else log[-4000:]
            for path,alias in [(dest,"$BUILD"),(tree,"$RUST_TREE"),(temp,"$TMPDIR"),(dest.parent,"$TARGET")]:
                detail=detail.replace(str(path),alias)
            row["output"]=detail
        print(label,p.returncode,row["passed"],row["failed"],row["ignored"],flush=True)
        section[label]=row
        return p.returncode==0 and row["passed"]>0
    results=[]
    results.append(suite("same_length","exact-session",["--lib"],["hostless_inspection_refuses_a_same_length_edit_after_its_source_read"]))
    for name in cases:
        results.append(suite(name,"exact-session",["--test",name]))
    results.append(suite("dependent","exact-session-host-engine"))
    section["all_requested_targets_passed"]=all(results)
    section["full_crate"]=False
    return all(results)
