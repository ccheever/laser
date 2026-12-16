"""Replay fields in the production join with state and the two lead-owned groups."""
import csv
import hashlib
import json
import os
from pathlib import Path
import sys

import check
import snapshots
check.evidence["base"] = snapshots.verify()
check.evidence["providers"] = snapshots.providers()

here = Path.cwd()
sys.path.insert(0,str(here.parent/'oracle'))
import combined

# The lead now selects dependency declarations from oracle/join.py.
# Its math imports use two identical definitions held by state.
order=[]
os.chdir(here.parent)
groups=[g for g in combined.manifest() if g['group'] in ('paint','state','fields','engine')]
code=combined.assemble(groups,order)
os.chdir(here)
assert all(any(p.startswith(g+'/') for p in order) for g in ['paint','state','fields','engine'])
check.evidence.update(order=order,sha256=hashlib.sha256(code.encode()).hexdigest())
check.evidence.update(compiler=os.getenv("K_PIN") or os.environ["LASER_PIN"],
                      binary_sha256=hashlib.sha256(Path(check.laser).read_bytes()).hexdigest())
rows=list(csv.reader(Path('oracle/vectors.tsv').open(),delimiter='\t'))
tests=check.video_tests([r for r in rows if r[0]=='video'])
tests+=check.site_tests.generate([r for r in rows if r[0] in ('site','sha')])
tests+=check.publication_tests.generate([r for r in rows if r[0] in ('key','nav','fault','extent','sort','sitefacts')])
for group in check.carried_tests.names:
    tests+=check.carried_tests.group_cases(rows,group)[0]

try:
    path=check.scratch/'lead_fields.lsrk'
    path.write_text(code)
    check.evidence['rungs'][1]={}
    for target in ('native64','wasm32'):
        stats=json.loads(check.run(check.laser,'verify',path,'--lean','--target='+target,'--json'))
        assert stats['ok'] and stats['lean_certify_ok']
        n=stats['lean_approved_sites']
        check.evidence['rungs'][1][target]=dict(approved=n,residual=stats['lean_total_sites']-n)
        print(target,n,flush=True)
    check.replay('lead_fields',code,tests,len(rows),[])
    check.evidence['passed']=True
finally:
    Path('lead.json').write_text(json.dumps(check.evidence,indent=2)+'\n')
