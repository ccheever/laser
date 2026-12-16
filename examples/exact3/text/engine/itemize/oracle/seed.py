"""Exercise one fault at a time against the exact three-arm replay."""
import hashlib
import json
import os
from pathlib import Path
import runpy
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[2]/"oracle"))
from run import compiler_pin, commands, test, scratch, here
from groups import fragment, members
import section

folder=Path(__file__).resolve().parent
section.folder=folder
plan=runpy.run_path(str(folder/"stage.py"))

def replay_source():
    section.scratch=folder/"vectors"
    body,counts,hashes=section.replay(plan)
    source="\n".join(fragment(here/p) for p in plan["support"])+"\n"
    source+="\n".join(fragment(p) for p in members("itemize"))+"\n"
    return source,body

def faults():
    source,body=replay_source()
    pin=compiler_pin()
    inputs=[folder/"seed.py",here/"oracle/test_report.py",here/"oracle/section.py",
            here/"oracle/run.py",here/"oracle/groups.py"]
    meta=pin+"".join(hashlib.sha256(p.read_bytes()).hexdigest() for p in inputs)
    cache=scratch/"mutants"
    cache.mkdir(exist_ok=True)
    records={}
    failures=[]
    baseline=source+body
    for name,before,after in [("control",None,None),*plan["mutations"]]:
        if before is not None:
            assert source.count(before)==1, name
        case=baseline if before is None else source.replace(before,after)+body
        key=hashlib.sha256((meta+baseline+case).encode()).hexdigest()
        path=cache/(key+".json")
        if not path.exists():
            commands.clear()
            try:
                result=test(case,name,before is not None)
            except RuntimeError as err:
                if before is None: raise
                print("FAILED",name,err,flush=True)
                failures.append(name)
                continue
            assert result>0
            path.write_text(json.dumps(dict(command=commands[-1],sha256=key,count=result)))
        records[name]=json.loads(path.read_text())
        assert records[name]["sha256"]==key
    assert pin==compiler_pin()
    assert not failures,failures
    return records

if __name__=="__main__":
    (scratch/"seeded.json").write_text(json.dumps(faults(),indent=2))
