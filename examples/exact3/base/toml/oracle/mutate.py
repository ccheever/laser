"""Reject only runtime counterexamples, never compile failures."""
import json
import subprocess
from bounded import bounded
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor


def mutations(laser, work, code, tests, group="mutations"):
    rules = Path(f"oracle/{group}.tsv").read_text().splitlines()

    def check(line):
        name, before, after = line.split("\t")
        assert code.count(before)==1, name
        source=work/("mut_"+name.replace("-","_")+".lsrk")
        source.write_text(code.replace(before,after)+tests)
        p=bounded([laser,"test",source,"--json"],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=480)
        try:
            failed=json.loads(p.stdout)["failed"]
        except (KeyError,ValueError):
            failed=0
        if not p.returncode or not failed:
            print(name,p.stdout[-500:],flush=True)
            return name,0
        print("refused",name,failed,flush=True)
        return name,failed

    with ThreadPoolExecutor(2) as pool:
        results=dict(pool.map(check,rules))
    assert all(results.values()),results
    return results
