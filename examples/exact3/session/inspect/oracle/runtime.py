"""An incorrect K answer must change the already passing interface test."""
from pathlib import Path
import os
import shlex
import shutil
import subprocess
from adapter.install import prepare
from results import summarize
from live import exercise


def perturbed(run,tree,dest,exe,temp):
    work=dest/"perturbed"
    work.mkdir(exist_ok=True)
    for name in ("board","types","inspect_model"):
        shutil.copyfile(dest/(name+".lsrk"),work/(name+".lsrk"))
    code=(dest/"inspect.lsrk").read_text()
    original="return ses_inspect_parse(s:, provenance: false)"
    assert code.count(original)==1 and code.count('b"no node is selected"')==1
    code=code.replace(original,'if base_compare(a: s, b: b"badge.contract:5")==0: return ses_inspect_parse(s: b"", provenance: false)\n\t'+original)
    code=code.replace('b"no node is selected"','b"inspection negative control"')
    (work/"inspect.lsrk").write_text(code)
    run(os.environ["LASER"],"build","inspect.lsrk","--lean","--release","--emit-abi",".","--static-lib","libinspect.a",cwd=work)
    prepare(tree,work/"overlay",work,run)
    opts=["--offline","--locked","--config","profile.dev.package.exact-session.codegen-units=193"]
    run("cargo","build",*opts,"-p","exact-cli","--bins",cwd=tree)
    name="shared_declaration_lookup_reports_both_use_ids"
    cmd=["cargo","test",*opts,"-p","exact-session","--test","interfaces_cli","--","--exact",name]
    print("perturbed",shlex.join(cmd),flush=True)
    p=subprocess.run(cmd,capture_output=True,cwd=tree,text=True)
    log=p.stdout+"\n"+p.stderr
    (dest/"perturbed.log").write_text(log)
    row=dict(command=shlex.join(cmd),exit=p.returncode)
    summarize(log,row,True,dest,tree,temp)
    assert p.returncode==101 and row["failures"]==[name],log[-1500:]
    assert "badge.contract:5" in row["output"] and "is no source place" in row["output"],row["output"]
    row["live"]=exercise(exe,tree,temp,perturbed=True)
    return row
