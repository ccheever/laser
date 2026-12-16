"""Replay survivors with additional focused tests, keeping the initial sweep intact."""
import hashlib, json, os, re, subprocess, tempfile
from pathlib import Path
from vectors import stage

extra=Path('oracle/errors.lsrk')
cache=Path('oracle/boundaries.json')

def check(folder,change):
    stage(folder)
    modules=[]
    for file in Path('order').read_text().split():
        lines=Path(file).read_text().splitlines()
        if change and file==change['file']:
            at=int(change['line'])-1
            assert lines[at].strip()==change['source'].strip()
            assert lines[at].count(change['was'])==1
            lines[at]=lines[at].replace(change['was'],change['became'])
        modules.extend(lines)
    tests=extra.read_text()
    names=re.findall(r'pub fn (test_lo_storage_\w+)\(\)',tests)
    assert names
    modules.extend([tests,'@export_abi','pub fn lo_storage_probe() -> u32:'])
    modules.extend(f'\tif not {name}(): return {i+1}' for i,name in enumerate(names))
    modules.append('\treturn 0')
    (folder/'limits.lsrk').write_text('\n'.join(modules)+'\n')
    subprocess.run([os.environ['LASER'],'build','limits.lsrk','--dev','--lean','--target=wasm32',
                    '--wasm-ld-arg=-zstack-size=2097152','-o','batch.wasm'],cwd=folder,check=True)
    result=int(subprocess.check_output(['node',Path('oracle/probe.cjs').resolve(),'batch.wasm'],cwd=folder))
    return names[result-1] if result else None

def verify(survivors,initial):
    key=hashlib.sha256(initial.read_bytes()+extra.read_bytes()+Path(__file__).read_bytes()).hexdigest()
    if cache.exists():
        prior=json.loads(cache.read_text())
        if prior['hash']==key and len(prior['refused'])==len(survivors) and all(prior['refused']):
            return prior['refused']
    with tempfile.TemporaryDirectory() as temp:
        folder=Path(temp)
        assert not check(folder,None)
        refused=[check(folder,f) for f in survivors]
        assert all(refused),list(zip(survivors,refused))
    cache.write_text(json.dumps(dict(hash=key,refused=refused),indent=2)+'\n')
    return refused
