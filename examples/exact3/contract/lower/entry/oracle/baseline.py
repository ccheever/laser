"""Reproduce the original six-file digest. Never launch a stale campaign."""
from pathlib import Path
import hashlib,json
here=Path(__file__).parent

def recorded(source,tests,compiler):
    files=(here/'baseline.txt').read_text().splitlines()
    staged={f:(here.parent/f).read_bytes() for f in files}
    body=b'\n'.join(staged.values())
    assert source.encode().endswith(body)
    staged['prefix']=source.encode()[:-len(body)]
    staged['tests']=tests.encode()
    staged['types.lsrk']=(here.parents[1]/'types.lsrk').read_bytes()
    staged['sources.txt']=(here/'baseline.txt').read_bytes()
    for f in ['mutant.py','wasm.js']: staged[f]=(here/f).read_bytes()
    version=hashlib.sha256(json.dumps(compiler,sort_keys=True).encode())
    for name in sorted(staged): version.update(staged[name])
    for name in ['sweep.py','vectors.tsv']: version.update((here/name).read_bytes())
    saved=json.loads((here/'sweep.json').read_text())
    assert saved['sha256']==version.hexdigest(), 'original sweep inputs changed'
    return saved

def snapshot():
    directory=here.parents[1]/'vendor/base'
    newest=max(p for p in (here.parents[3]/'base/snapshot').iterdir() if p.name.isdigit())
    files=sorted(p.relative_to(directory) for p in directory.rglob('*.lsrk'))
    assert files
    for name in files:
        assert (directory/name).read_bytes()==(newest/name).read_bytes(),name
    print('base snapshot',newest.name,len(files),'identical K files',flush=True)
    return dict(snapshot=newest.name,files=len(files))
