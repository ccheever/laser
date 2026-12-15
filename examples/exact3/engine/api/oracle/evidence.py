from collections import Counter
from pathlib import Path
import json
import os
import platform
import re

scratch = Path(os.environ['LANE_ROOT']) / 'scratch'
def read(name):
    return (scratch/name).read_text()

def tests(log):
    result = re.findall(r'test result: ok. (\d+) passed; 0 failed; (\d+) ignored',read(log))
    assert result
    return {name:sum(int(r[i]) for r in result) for i,name in enumerate(['passed','ignored'])}

proofs = {}
for target in ['native64','wasm32']:
    proof = json.loads(read(target+'.json'))
    assert proof['ok'] and proof['lean_certify_ok']
    approved = proof['lean_approved_sites']
    proofs[target] = dict(approved=approved, residual=proof['lean_total_sites']-approved)
results = dict(rust='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
               compiler=(Path(os.environ['KPORT'])/'compiler-pin').read_text().strip(),
               host=platform.platform(), command='bash check.sh',
               harvest={cfg:tests(cfg+'.harvest') for cfg in ['default','selected']},
               vectors=dict(Counter(line.split()[0] for line in read('answers').splitlines())),
               rungs={'1':dict(command='bash oracle/check.sh',lean=proofs)})
print(json.dumps(results,indent=2))
Path('evidence.json').write_text(json.dumps(results,indent=2)+'\n')
