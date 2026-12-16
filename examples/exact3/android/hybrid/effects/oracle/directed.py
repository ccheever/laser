"""Recheck directed faults only when the exact replay graph changes."""
import hashlib
import json
import os
from pathlib import Path
import subprocess

here = Path(__file__).resolve().parent


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def directed(c, src, changes):
    work = c.WORK
    runner = c.ROOT / "oracle/group.js"
    ledger = here/"directed.json"
    files = [runner, here/"directed.py", *(work/f for f in ("types.lsrk","text.lsrk","error.lsrk"))]
    key = dict(compiler=os.environ["K_PIN"], graph=hashlib.sha256(src.encode()).hexdigest(),
               inputs={p.name:sha(p) for p in files}, edits=[list(pair) for pair in changes])
    for before, after in changes:
        assert before!=after and src.count(before)==1, before
    if ledger.exists():
        saved=json.loads(ledger.read_text())
        if saved["key"]==key:
            assert len(saved["failures"])==len(changes) and all(saved["failures"])
            c.LOG.append("verified "+str(len(changes))+" directed refusals against oracle/directed.json")
            return changes
    # The unmodified Wasm executable has already passed the vector test.
    # Run every exported boundary test as well before testing any edit.
    c.run(["node",str(runner),"effects","all"])
    target = work/"fault.lsrk"
    output = work/"directed"
    output.mkdir(exist_ok=True)
    build = [c.LASER,"build",target.name,"--release","--lean","--target=wasm32",
             "--wasm-ld-arg=-zstack-size=524288","-o","directed/cases.wasm"]
    errors = []
    for i,(before,after) in enumerate(changes):
        target.write_text(src.replace(before,after))
        c.run(build)
        p=subprocess.run(["node",str(runner),"effects","all"],cwd=output,text=True,
                         stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (work/f"fault_{i}.log").write_text(p.stdout)
        if p.returncode and ("AssertionError" in p.stdout or "RuntimeError: unreachable" in p.stdout):
            errors.append("wasm32")
        else:
            assert p.returncode==0, p.stdout
            p=subprocess.run([c.LASER,"test",target.name,"--pilot-fuel","200000000",
                              "--native-timeout-ms","3600000"],cwd=work,text=True,
                             stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            (work/f"fault_{i}.log").write_text(p.stdout)
            assert p.returncode==1 and "FAIL test_ah_" in p.stdout, p.stdout
            errors.append("laser test")
        print("refused",before,flush=True)
    ledger.write_text(json.dumps(dict(key=key,failures=errors),indent=2)+"\n")
    return changes
