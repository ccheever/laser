"""Refuse each public filesystem operation returning early, one at a time."""
from concurrent.futures import ThreadPoolExecutor
import json
import re
import subprocess as sp
from pathlib import Path
from sweep import work, pilot, joined, helper_source

body=joined()
checks=helper_source()+"\n"+"".join(Path("oracle", f+".txt").read_text()
                    for f in ["vectors", "operations", "seeded", "private"]).expandtabs(2)
pattern=r"(?m)^(pub fn (efs_\w+)\(.*\) -> (\w+):\n)(?:  .*\n)+"
matches=list(re.finditer(pattern,body))
assert len(matches)==body.count("pub fn efs_")>0


def bypass(m):
    literal="false" if m[3]=="bool" else "0"
    mutant=body[:m.start()]+m[1]+"  return "+literal+"\n"+body[m.end():]
    result=sp.run([pilot],input=mutant+"\n"+checks,text=True,capture_output=True,timeout=60)
    if result.returncode==0:
        print("survived",m[2],flush=True)
        return m[2],None
    assert result.returncode==1 and result.stderr.startswith("test_efs_"),(m[2],result.stderr[:800])
    return m[2],result.stderr.split()[0]


with ThreadPoolExecutor(max_workers=2) as pool:
    failures=dict(pool.map(bypass,matches))
(work/"entries.json").write_text(json.dumps(failures,indent=2)+"\n")
assert all(failures.values()),"unrefused entry bypass"
print("Rejected individual early returns",len(failures))
