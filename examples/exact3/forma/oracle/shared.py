"""Verify the public sibling modules with a separate K caller."""
import hashlib
import json
import sys
from pathlib import Path
import check as c
from vendor import stage

def verify():
    modules = {}
    dst = c.work / "siblings"
    stage(dst, tests=True)
    for src in sorted(Path("shared").glob("test_*.lsrk")):
        owner = src.with_name(src.name[5:])
        assert owner.is_file()
        test = json.loads(c.run(c.laser,"test",dst/src.name,"--json"))
        assert test["ok"] and test["passed"] and test["arms"]==c.arms
        wasm = c.work/(src.stem+".wasm")
        build = json.loads(c.run(c.laser,"build",dst/src.name,"--release","--lean",
                                 "--target=wasm32","-o",wasm,"--json"))
        assert build["ok"] and build["verification_mode"]=="lean4"
        actual = json.loads(c.run("node",c.oracle/"wasm.mjs",wasm))
        assert len(actual)==test["passed"]
        modules[str(owner)] = dict(sha256=hashlib.sha256(owner.read_bytes()).hexdigest(),
                                   passed=test["passed"],arms=test["arms"],wasm=actual,
                                   approved=build["lean_approved"],
                                   residual=build["lean_total"]-build["lean_approved"])
    assert set(modules)=={str(p) for p in Path("shared").glob("*.lsrk") if not p.name.startswith("test_")}
    audit=json.loads(c.run(sys.executable,"oracle/group_audit.py","shared","recorded"))
    c.stage["shared"] = dict(modules=modules,audit=audit)

if __name__=="__main__":
    c.work=c.target_dir/"forma-shared"
    c.work.mkdir(exist_ok=True,parents=True)
    c.stage=c.report["rung2"]
    verify()
    c.write(Path("shared/evidence.json"),json.dumps(c.report,indent=2)+"\n")
    print(c.stage["shared"])
