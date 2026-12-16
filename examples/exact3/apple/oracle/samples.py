"""Only reuse complete local sweeps for the same compiler and source inputs."""
import hashlib, json, os
from pathlib import Path

names=('accessibility','revision','link_table','links','seek','identifiers','cursor',
       'identifier_io','admission','registry','diagnostics')

def digest(data):
    return hashlib.sha256(data).hexdigest()

def inputs(name,root):
    assert name in names
    paths=[root/'oracle'/p for p in ('mutant.py','mutate.py','samples.py','join.py','replay.py',
            'native.py','wasm.js','vectors.txt','diagnostics.txt','plan_deps.txt')]
    paths.extend((root/'oracle').glob('*private.lsrk'))
    paths.extend((root/'vendor').rglob('*.lsrk'))
    paths.extend([root/'types.lsrk',root/'shared/hooks.lsrk',root/(name+'.lsrk')])
    if name in ('identifiers','cursor'):
        paths.append(root/'identifiers.lsrk')
    elif name in ('diagnostics','admission'):
        paths.extend([root/'diagnostic_fields.lsrk',root/'diagnostics.lsrk'])
    elif name!='registry':
        paths.extend(root/(n+'.lsrk') for n in
                     ('accessibility','revision','link_table','links','seek','identifier_io','registry'))
    return dict(compiler=os.environ['K_PIN'],seed=1,limit=40,
                files={str(p.relative_to(root)):digest(p.read_bytes()) for p in sorted(set(paths))})

def lookup(name,root,work):
    receipt=work/(name+'.sample.json')
    out=work/(name+'.tsv')
    if not receipt.exists() or not out.exists(): return None
    saved=json.loads(receipt.read_text())
    if saved['inputs']!=inputs(name,root): return None
    if saved['result']!=digest(out.read_bytes()): return None
    return saved['result']

def save(name,root,work):
    receipt=work/(name+'.sample.json')
    record=dict(inputs=inputs(name,root),result=digest((work/(name+'.tsv')).read_bytes()))
    receipt.write_text(json.dumps(record,indent=2)+'\n')
