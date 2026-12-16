"""Join reachable declarations from the published dependency snapshots."""
from pathlib import Path
import hashlib
import json
import re

vendor=Path(__file__).resolve().parents[2]/'vendor'
modules=[]
for name in Path(__file__).with_name('seam.order').read_text().split():
    if name.startswith('vendor/canvas/'):
        continue
    modules.append(name[7:] if name.startswith('vendor/') else 'data/seam/'+name)
modules.extend(['contract/lower/foundation/bytes','contract/lower/sources/fetches',
                'plan/analysis/common','plan/analysis/device_table'])
declarations={}
inputs={}
pattern=r'(?m)^((?:@\w+\n)*(?:pub )?(?:fn|record|sum|const|owner) (\w+)\b)'
for name in modules:
    raw=(vendor/(name+'.lsrk')).read_bytes()
    inputs[name]=hashlib.sha256(raw).hexdigest()
    code=raw.decode()
    found=list(re.finditer(pattern,code))
    for i,match in enumerate(found):
        key=match[2]
        stop=found[i+1].start() if i+1<len(found) else len(code)
        assert key not in declarations,key
        declarations[key]=code[match.start():stop]
needed={'seam_grants_scan','seam_grants_link','seam_grants_word',
        'cl_send_using','pa_find','PA_NAMES','PA_PURPOSE','PA_FULL'}
pending=list(needed)
while pending:
    key=pending.pop()
    words=set(re.findall(r'\b\w+\b',
                         re.sub(r'(?m)^\s*//.*','',declarations[key])))
    new=(words & declarations.keys())-needed
    pending.extend(new)
    needed.update(new)
pieces=[v.expandtabs(2) for k,v in declarations.items() if k in needed and not k.startswith('base_')]
print(len(pieces),'dependency declarations')
header='from "text.lsrk" import base_compare, base_scalar, base_validate\n'
bridge='''
pub fn cli_named_purpose(name: Slice[u8]) -> bool:
  facets no_gc, fuel
  let id=pa_find(s: PA_NAMES, key: name)
  return id!=PA_FULL and PA_PURPOSE[id]!=0
'''
Path('grant_deps.lsrk').write_text(header+'\n'.join(pieces)+bridge)
Path('grant_deps.inputs.json').write_text(json.dumps(inputs,sort_keys=True)+'\n')
