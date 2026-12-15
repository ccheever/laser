"""Compare the actual CLI streams with a fixed argv[0] and elapsed clock."""
import json
import os
import re
import subprocess
from .overlay import work, tree, tool
from inputs import commands

def capture():
    command=["cargo","build","--offline","--locked","-p","exact-apple-tool",
             "--bin","exact-apple-tool","--message-format=json"]
    env=dict(os.environ,DIAG_ROOT=str(work),DIAG_BINDINGS=str(work/"abi/diagnostics.rs"),
             DIAG_PROBE_ONLY="1")
    result=subprocess.run(command,cwd=tree,env=env,text=True,capture_output=True)
    if result.returncode:
        raise RuntimeError(result.stdout[-2000:]+result.stderr[-500:])
    exe,=[v["executable"] for v in map(json.loads,result.stdout.splitlines()) if v.get("executable")]
    rows=[]
    for args in commands(tool/"src")+[["build","simulator","--app","foo/🌍","core"],
                                    ["test","device","quotes\"\t\\\n"]]:
        r=subprocess.run(["exact-apple-tool",*args],executable=exe,cwd=tree,env=env,capture_output=True)
        envelope=json.loads(r.stdout)
        assert r.returncode==envelope["exit_code"] and r.returncode!=0
        assert isinstance(envelope["receipt"]["elapsed_ms"],int)
        wire,n=re.subn(rb'"elapsed_ms":[0-9]+(?=\}\}\n$)',b'"elapsed_ms":0',r.stdout)
        assert n==1
        rows.append([args,r.returncode,wire.decode(),r.stderr.decode()])
    return rows

def compare(original):
    actual=capture()
    assert len(actual)==len(original)
    for a,b in zip(original,actual):
        if a!=b:
            raise ValueError(f"CLI differs\nRust {a}\nK {b}")
    print("CLI streams and exit codes",len(actual),flush=True)
    return dict(command="cargo build --offline --locked -p exact-apple-tool --bin exact-apple-tool --message-format=json",
                passed=len(actual),normalized=["argv[0]","receipt.elapsed_ms"])
