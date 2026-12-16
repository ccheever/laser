"""Isolate one faulty function and its witness per test in one Laser invocation."""
import json
from pathlib import Path
import re


def functions(s):
    return {m[1]:m[0] for m in re.finditer(
        r"^(?:pub )?fn (\w+)\(.*\n(?:\t.*\n)*",s+"\n",re.M)}


def refuse(run,laser,work,source,tests):
    code=functions(source+"\n"+tests)
    seeds=Path("oracle/seeds.tsv").read_text().splitlines()
    cases=[]
    mutants=[code["ses_driver_fresh_decimal"]]
    for i,line in enumerate(seeds):
        case,name,old,new=line.split("\t")
        assert old in code[name],line
        original="test_ses_driver_"+case
        helper="ses_driver_mutant_"+str(i)
        witness="test_ses_driver_seed_"+str(i)
        body=code[name].replace(old,new,1).replace(name+"(",helper+"(")
        test=code[original].replace(original+"(",witness+"(")
        if "ses_driver_reply(" in test:
            test=(code["ses_driver_reply"]+test).replace("ses_driver_reply(","ses_driver_done_"+str(i)+"(")
        if name=="ses_driver_next":
            test=(code["ses_driver_schedule"]+test).replace("ses_driver_schedule(","ses_driver_collect_"+str(i)+"(")
        assert name+"(" in test,line
        mutants.extend([body,test.replace(name+"(",helper+"(")])
        cases.append(witness)
    path=work/"faults.lsrk"
    path.write_text(source+"\n"+"\n".join(mutants))
    p=run(laser,"test",path,"--json",check=False)
    if not p.stdout.startswith("{"): raise RuntimeError(p.stderr[-1200:])
    data=json.loads(p.stdout)
    entry=data["entries"][0]
    assert entry["status"]=="complete",entry.get("error")
    failed=[t["name"] for t in entry["tests"] if t["status"]=="failed"]
    assert entry["status"]=="complete" and p.returncode==1 and set(failed)==set(cases),(
        entry.get("error"),[seeds[j] for j,c in enumerate(cases) if c not in failed])
    return seeds
