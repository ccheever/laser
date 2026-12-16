"""Small source faults must compile and then fail an actual replay."""
import json, subprocess
from pathlib import Path

faults=[
    ("inclusive tolerance","delta<=tolerance","delta<tolerance"),
    ("baseline array","errors=errors|64","errors=errors|0"),
    ("pixel identity","errors=errors|128","errors=errors|0"),
]

def check(work, laser, env, passed):
    source=(work/"tests.lsrk").read_text()
    refused={}
    for label,old,new in faults:
        assert source.count(old)==1,old
        (work/"fault.lsrk").write_text(source.replace(old,new))
        p=subprocess.run([laser,"test","fault.lsrk","--json","--pilot-fuel","200000000"],
            cwd=work,env=env,capture_output=True,text=True)
        r=json.loads(p.stdout)
        assert p.returncode==1 and r["failed"] and not r["entry_errors"],(label,p.stderr,r["failures"][:1])
        assert r["entries"][0]["status"]=="complete" and r["passed"]+r["failed"]==passed
        refused[label]=r["failed"]
    print(len(refused),"faults refused",flush=True)
    return refused
