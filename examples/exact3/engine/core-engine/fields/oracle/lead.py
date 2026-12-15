"""Replay fields in the production join with the two lead-owned groups."""
import csv
import hashlib
import json
import os
from pathlib import Path
import sys

import check

here = Path.cwd()
sys.path.insert(0,str(here.parent/'oracle'))
import combined

# These files are the exact sections needed from the unchanged vendor
# sources. Other functions in those modules require unrelated crates.
for name, source, begin, end in [
    ('whitespace','base/004/text',173,179),
    ('date','engine/stdlib/time',1,34),
    ('image_edges','kernel/schema/enums',31,52),
    ('unpack','kernel/schema/scroll_edge',104,109),
    ('utf8','scene/reorder_payload',3,5),
]:
    lines=Path('vendor/'+source+'.lsrk').read_bytes().splitlines(keepends=True)
    assert Path('integration/'+name+'.lsrk').read_bytes()==b''.join(lines[begin-1:end])

# The state group also takes part of integral.lsrk. Only the private
# helper is renamed. Check the three ranges before every combined run.
math=Path('vendor/base/libm/integral.lsrk').read_bytes().splitlines(keepends=True)
local=b''.join(math[:24]+math[36:40]+math[44:48]).replace(b'base_m_integral',b'ce_fields_integral')
assert Path('integration/integral.lsrk').read_bytes()==local

order=[]
os.chdir(here.parent)
groups=[g for g in combined.manifest() if g['group'] in ('paint','fields','engine')]
code=combined.assemble(groups,order)
os.chdir(here)
assert all(any(p.startswith(g+'/') for p in order) for g in ['paint','fields','engine'])
check.evidence.update(order=order,sha256=hashlib.sha256(code.encode()).hexdigest())
check.evidence.update(compiler=os.getenv("K_PIN") or os.environ["LASER_PIN"],
                      binary_sha256=hashlib.sha256(Path(check.laser).read_bytes()).hexdigest())
rows=list(csv.reader(Path('oracle/vectors.tsv').open(),delimiter='\t'))
tests=check.video_tests([r for r in rows if r[0]=='video'])
tests+=check.site_tests.generate([r for r in rows if r[0] in ('site','sha')])
tests+=check.publication_tests.generate([r for r in rows if r[0] in ('key','nav','fault','extent','sort')])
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
