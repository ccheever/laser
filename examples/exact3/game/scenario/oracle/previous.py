from source import joined as join_modules
"""Reuse only byte-identical, reachability-selected kmutate inputs on a pin update."""
from pathlib import Path
import hashlib, json, re
from cases import cases
from mutants import select

def digest(data):
    return hashlib.sha256(data).hexdigest()

def source(root):
    modules=(root/'modules').read_text().split()
    body=join_modules(root)
    oracle=root/'oracle'
    replay='\n'.join(p.read_text() for p in sorted(oracle.glob('*.lsrk'))+
                      sorted((oracle/'seeds').glob('*.lsrk')))
    vectors=(oracle/'vectors.txt').read_bytes()
    return body,vectors,body+replay+''.join(cases(vectors.decode(),{}).values())

def fixed_tests(src,module):
    # Select the actual test definitions, excluding following declarations
    # or comments that a lexical slice may happen to retain.
    selected=select(src,file=module)
    return dict(re.findall(r'^(?:pub )?fn (test_sc_\w+)(.*?\n(?:[ \t].*\n)*)',selected,re.M))

def previous(root,src,names,batches,archives):
    from receipts import inputs
    old=json.loads((root/'mutation-evidence.json').read_text())
    body,vectors,prior=source(root)
    assert old['source_sha256']==digest(body.encode())
    assert old['vectors_sha256']==digest(vectors)
    assert old['suite_sha256']==digest(prior.encode())
    assert old['timed_out']==0
    reusable={}
    origins={}
    for archive in [root,*archives]:
        report=json.loads((archive/'mutation-evidence.json').read_text())
        pin=report['laser']
        batch=inputs(archive,pin,report['compiler_sha256'])
        assert report['vectors_sha256']==batch['vectors_sha256']
        origins[pin]=(archive,batch,source(archive)[2])
    for name in names:
        path=Path(name)
        if name not in old['files'] or (root/path).read_bytes()!=path.read_bytes(): continue
        row=old['files'][name]
        pin=row.get('laser',old['laser'])
        assert row['sha256']==digest(path.read_bytes()),name
        assert row['seeded']==row['refused']+row['survived']
        if 'batch' in row:
            module=path.read_text()
            if fixed_tests(src,module)!=fixed_tests(prior,module): continue
            batch=old['batches'][row['batch']]
            ident='historical-'+digest(json.dumps(batch,sort_keys=True).encode())[:16]
            batches[ident]=batch
            reusable[name]=dict(row,batch=ident)
            continue
        archive,batch,original=origins[pin]
        assert (archive/name).read_bytes()==path.read_bytes()
        module=path.read_text()
        before=fixed_tests(original,module)
        after=fixed_tests(src,module)
        assert before and before.items()<=after.items(),name
        ident='historical-'+pin[:12]
        batches[ident]=batch
        reusable[name]=dict(row,laser=pin,batch=ident,
            original_tests=len(before),additional_tests=sorted(set(after)-set(before)),
            selected_sha256=digest(select(original,file=module).encode()),
            compiler_sha256=row.get('compiler_sha256',old['compiler_sha256']))
    return reusable
