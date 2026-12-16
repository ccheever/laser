"""Reproduce a mutation sample only for the exact source and test inputs."""
from build import *
def fingerprint(name):
    import hashlib, mutate
    pin=os.environ['K_PIN']
    h=hashlib.sha256(pin.encode())
    paths=sorted((root/'vendor').rglob('*.lsrk'))+[root.parent/'types.lsrk']
    if name=='measure':
        paths.extend([root/'measure.lsrk', root/'oracle/vectors.txt',root.parent/'oracle/group.py'])
    else:
        h.update(mutate.mutation_source(name).encode())
        if name in ('callback','bucket'):
            paths.append(root/'oracle/owner.rs')
        if name in ('fonts','flow'):
            h.update(mutate.driver_text(name).encode())
            paths.append(root/'records/blocks.lsrk')
    for p in paths+[root.parent/'oracle/wasm.js']:
        h.update(p.read_bytes())
    return {'compiler':pin,'inputs_sha256':h.hexdigest()}
def stamp(name):
    file=root/'oracle/sweeps.json'
    records=json.loads(file.read_text()) if file.exists() else {}
    records[name]=fingerprint(name)
    file.write_text(json.dumps(records,indent=2,sort_keys=True)+'\n')

def isolated(name):
    """Only the source and probes for this file, independent of joined siblings."""
    import hashlib, mutate, wire
    h=hashlib.sha256(os.environ['K_PIN'].encode())
    h.update(library(name).encode())
    paths=sorted((root/'vendor').rglob('*.lsrk'))+[root.parent/'types.lsrk',root.parent/'oracle/wasm.js']
    if name=='bucket':h.update((root/'oracle/owner.rs').read_text().split('let mut b=bucket::')[1].encode())
    elif name=='callback':h.update((root/'oracle/owner.rs').read_text().split('let mut b=bucket::')[0].encode())
    elif name=='styled':h.update((mutate.tests()+(root/'oracle/private.lsrk').read_text()).encode())
    elif name=='cache':h.update((mutate.cache()+(root/'oracle/private.lsrk').read_text()).encode())
    elif name=='corpus':
        tests=wire.wire_tests()
        h.update(tests[:tests.index('pub fn test_apple_reflow_boundary')].encode())
        h.update(tests[tests.index('pub fn test_apple_benchmark_limits'):].split('@export_abi')[0].encode())
    else:raise ValueError(name)
    for path in paths:h.update(path.read_bytes())
    return h.hexdigest()

def validated(name):
    records=json.loads((root/'oracle/sweeps.json').read_text())
    row=records[name]
    actual=fingerprint(name)
    assert row['compiler']==actual['compiler']
    if row['inputs_sha256']==actual['inputs_sha256']:return dict(**row,scope='entire join')
    assert row.get('isolated_sha256')==isolated(name),name
    return dict(**row,scope='historical join, unchanged file and targeted tests')
