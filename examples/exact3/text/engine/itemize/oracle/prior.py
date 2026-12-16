"""Recompute the original keys with the actual current programs.

Use the archived harness digests from 932d17dc5d for historical receipts.
The joined input, replay body, owner test, compiler and every seeded
program are reconstructed here, including after lead harness changes.
"""
from pathlib import Path
import hashlib
import json
import sweep
import seed
from run import compiler_pin

folder=Path(__file__).resolve().parent
prior=json.loads((folder/"prior.json").read_text())

def fingerprint(mode):
    h=hashlib.sha256(compiler_pin().encode())
    paths=["oracle/stage.py","oracle/sweep.py","../oracle/section.py","../oracle/run.py","../oracle/groups.py"]
    if mode=="arena": paths.append("oracle/storage.py")
    for p in paths: h.update(bytes.fromhex(prior[p]))
    if mode=="owner":
        for path in [folder.parent/"buffer.lsrk",folder/"owner.py",folder/"owner.rs"]:
            h.update(hashlib.sha256(path.read_bytes()).digest())
    else:
        h.update(sweep.source(mode=="arena").encode())
    return h.hexdigest()

def fixed(data):
    assert data["compiler"]==compiler_pin()
    inputs=["oracle/seed.py","../oracle/test_report.py","../oracle/section.py","../oracle/run.py","../oracle/groups.py"]
    meta=compiler_pin()+"".join(prior[p] for p in inputs)
    source,body=seed.replay_source()
    baseline=source+body
    rows={r["sha256"]:r for r in data["results"]}
    verified={}
    for name,before,after in [("control",None,None),*seed.plan["mutations"]]:
        if before is not None: assert source.count(before)==1,name
        case=baseline if before is None else source.replace(before,after)+body
        key=hashlib.sha256((meta+baseline+case).encode()).hexdigest()
        row=rows.pop(key)
        assert row["count"]>0 and row["command"].split()[2]==name+".lsrk"
        verified[name]=row
    assert not rows
    return verified
