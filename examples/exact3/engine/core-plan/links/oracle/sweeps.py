"""Bind each sampled result to the particular replay that was swept."""
import hashlib
import json
from pathlib import Path
from replay import replay
from source import implementation


def sha(data):
    return hashlib.sha256(data).hexdigest()


def files(paths):
    return sha(json.dumps({str(f):sha(Path(f).read_bytes()) for f in paths},sort_keys=True).encode())


def sample(group,types,pin):
    rows=[line for line in Path("oracle/kmutate.tsv").read_bytes().splitlines(True)
          if line.startswith((group+".lsrk\t").encode())]
    assert rows
    if group=="plan_store":
        shared=types.parent/"shared"
        source=Path("plan_store.lsrk").read_bytes()
        source+=b"".join((shared/name).read_bytes() for name in ("plan_ref_types.lsrk","plan_ref.lsrk"))
        cases=Path("oracle/plan_store.lsrk").read_bytes()
    else:
        source=implementation(types,group).encode()
        cases=replay(Path("oracle/vectors.tsv").read_text(),group).encode()
    scripts=["check.sh","oracle/check.py","oracle/replay.py","oracle/source.py"]
    if Path("oracle/holders.py").exists(): scripts.append("oracle/holders.py")
    return dict(compiler=pin,k=sha(Path(group+".lsrk").read_bytes()),
                joined=sha(source),tests_and_vectors=sha(cases),scripts=files(scripts),
                vendor=files(p for p in Path("vendor").rglob("*") if p.is_file()),
                results=sha(b"".join(rows)),samples=len(rows))


def verify(types,pin):
    recorded=json.loads(Path("oracle/sweeps.json").read_text())
    assert set(recorded)=={f.stem for f in Path(".").glob("*.lsrk")}
    report={}
    for group,old in recorded.items():
        now=sample(group,types,pin)
        changed=sorted(k for k in now if now[k]!=old[k])
        if "results" in changed or "samples" in changed:
            raise ValueError(f"{group}: mutation result mismatch")
        # Keep historical samples at their own pins. Never reuse one
        # across a change of toolchain, joined code or replay harness.
        report[group]=dict(compiler=old["compiler"],samples=old["samples"],
                           reusable=not changed,changed=changed)
    return report
