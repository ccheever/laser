"""Verify recorded fast sweeps against the actual compiled client and its inputs."""
from pathlib import Path
import csv
import hashlib
import json
import os
import shutil

def digest(data):
    return hashlib.sha256(data).hexdigest()

def files(paths):
    entries=[(str(p),digest(p.read_bytes())) for p in sorted(set(paths)) if p.is_file()]
    assert entries
    return digest(json.dumps(entries,separators=(',',':')).encode())

def toolchain():
    return dict(pin=os.environ.get('LASER_PIN') or os.environ['K_PIN'],
                compiler=digest(Path(shutil.which(os.environ['LASER'])).read_bytes()),
                vendor=files(Path('vendor').rglob('*')))

def inputs(key,api,client):
    scripts=[Path('shared/vendor.py'),Path('shared/oracle/check_module.py'),
             Path('shared/oracle/clients.py'),Path('oracle/wasm.mjs')]
    if key in {'calculation','insets','validation','wide_values','grid_wire','gradient_ramp','variables','wire_mask','animation','byte_keys','borders','grammar_ops','box_controls','effect_link','font_rows','build_files','geometry','arc_ranges','family','dispatch','equivalence','hold_rows','block_pool','font_math','field_ids','entry_parsers'}:
        scripts.append(Path('shared/oracle/isolated.py'))
    if key=='geometry':
        scripts.append(Path('shared/oracle/svg_api.py'))
    if key=='gradient_ramp':
        scripts.append(Path('shared/oracle/color_api.py'))
    scripts.extend(Path('oracle')/f for f in ['focus.py','groups.py','style_ledger.py','schema.py'])
    scripts.extend(Path('.').glob('*/oracle/provider.py'))
    vectors=[Path('shared/oracle')/(key+s) for s in ('_tests.lsrk','.txt','.rs')]
    # Hash the production builder, independently of unrelated changes in
    # the Rust harness or the deterministic refusal scheduler in these files.
    import ast
    builder=[]
    for path,names in [('oracle/check.py',('source','production')),('oracle/writers.py',('entries',))]:
        src=Path(path).read_text()
        functions=[ast.get_source_segment(src,n) for n in ast.parse(src).body
                   if getattr(n,'name','') in names]
        assert len(functions)==len(names)
        builder.extend(functions)
    return dict(**toolchain(),scripts=files(scripts),builder=digest('\n'.join(builder).encode()),
                vectors=files(vectors),
                source=files([Path('shared/linked')/(key+'.lsrk')]),
                records=files([Path('shared/types.lsrk'),Path('shared/records.lsrk')]),
                module=digest(api.encode()),client=digest(client.encode()))

def result(key,api,client):
    path=Path('shared/oracle/sweeps')/(key+'.tsv')
    with path.open() as stream:
        trials=list(csv.DictReader(stream,delimiter='\t'))
    assert 0<len(trials)<=40 and all(row['file']=='shared/linked/'+key+'.lsrk' for row in trials)
    with open('shared/oracle/sweeps.tsv') as stream:
        row,=[r for r in csv.DictReader(stream,delimiter='\t') if r['file']=='linked/'+key+'.lsrk']
    assert int(row['seeded'])==len(trials)
    assert int(row['refused'])==sum(t['result']=='refused' for t in trials)
    assert int(row['survived'])==sum(t['result']=='SURVIVED' for t in trials)
    assert int(row['survived'])==int(row['refused_after_new_tests'])+int(row['equivalent'])
    assert int(row['timeout'])==0 and int(row['refused'])+int(row['survived'])==len(trials)
    return dict(inputs=inputs(key,api,client),trials=digest(path.read_bytes()),result=row)

def verify(key,api,client):
    path=Path('shared/oracle/sweeps')/(key+'.json')
    expected=json.loads(path.read_text())
    actual=result(key,api,client)
    if expected!=actual:
        changed=[k for k,v in actual['inputs'].items() if expected['inputs'].get(k)!=v]
        raise ValueError(f'{key} fast sweep drift {changed}, compare {path} and repeat the affected sweep')
    return actual
