"""Reuse only byte-identical, reachability-selected kmutate inputs on a pin update."""
from pathlib import Path
import hashlib, json, re
from cases import cases
from mutants import select

def digest(data):
    return hashlib.sha256(data).hexdigest()

def source(root):
    modules=(root/'modules').read_text().split()
    body='\n'.join(re.sub(r'^from "fields.lsrk" import .*$', '',(root/f).read_text(),flags=re.M)
                   for f in modules)
    oracle=root/'oracle'
    replay='\n'.join(p.read_text() for p in sorted(oracle.glob('*.lsrk'))+
                      sorted((oracle/'seeds').glob('*.lsrk')))
    vectors=(oracle/'vectors.txt').read_bytes()
    return body,vectors,body+replay+''.join(cases(vectors.decode(),{}).values())

def previous(root,src,names):
    old=json.loads((root/'mutation-evidence.json').read_text())
    for name in ['seed.py','cases.py','mutants.py','wasm.mjs']:
        path=Path('oracle')/name
        assert (root/path).read_bytes()==path.read_bytes(),path
    body,vectors,prior=source(root)
    assert old['source_sha256']==digest(body.encode())
    assert old['vectors_sha256']==digest(vectors)
    assert old['suite_sha256']==digest(prior.encode())
    assert old['timed_out']==0
    reusable={}
    for name in names:
        path=Path(name)
        if name not in old['files'] or (root/path).read_bytes()!=path.read_bytes(): continue
        row=old['files'][name]
        assert row['sha256']==digest(path.read_bytes()),name
        assert row['seeded']==row['refused']+row['survived']
        module=path.read_text()
        if select(src,file=module)!=select(prior,file=module): continue
        reusable[name]=dict(row,laser=row.get('laser',old['laser']),
                            compiler_sha256=row.get('compiler_sha256',old['compiler_sha256']))
    return reusable
