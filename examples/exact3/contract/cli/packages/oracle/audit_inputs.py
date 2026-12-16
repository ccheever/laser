"""Bind a mutation result to its complete replay input and the active compiler."""
import hashlib,json
from functools import lru_cache
from group_runner import work,repo,oracle,evidence

@lru_cache(maxsize=1)
def vendor():
    h=hashlib.sha256()
    for folder in ['vendor/base','modules/vendor/syntax']:
        for path in sorted((repo.parent/folder).rglob('*')):
            if path.is_file():
                h.update(str(path.relative_to(repo.parent)).encode()+b'\0')
                h.update(hashlib.sha256(path.read_bytes()).digest())
    return h.hexdigest()

def runner_hash():
    # The mutation command runs the imports, copy() and the main guard.
    # sample() is the caller and is never executed in a mutated tree.
    code=(oracle/'audit.py').read_text()
    executed=code[:code.index('def sample(')]+code[code.index("if __name__=="):]
    return hashlib.sha256(executed.encode()).hexdigest()

def fingerprint(module,file,limit):
    pin=evidence['compiler_pin']
    inputs={'compiler_pin':pin,'exact3_pin':evidence['exact3_pin'],'vendor':vendor(),
            'file':file,'limit':limit,'seed':1}
    vectors={'reader':['readers'],'typed':['readers','permissions','signature']}.get(module,[module])
    for name in vectors:
        path=oracle/(name+'.tsv')
        inputs[path.name]=hashlib.sha256(path.read_bytes()).hexdigest()
    for name,path in [
        ('implementation',repo/file),('join',work/(module+'.lsrk')),('tests',work/(module+'_test.lsrk')),
        ('shared',repo.parent/'shared.lsrk'),('paths',repo.parent/'paths/workspace_policy.lsrk'),
        ('wasm',repo.parent/'shared/oracle/wasm.js')]:
        inputs[name]=hashlib.sha256(path.read_bytes()).hexdigest()
    if module=='typed':
        inputs['frames']=hashlib.sha256((repo/'frames.lsrk').read_bytes()).hexdigest()
    return hashlib.sha256(json.dumps(inputs,sort_keys=True).encode()).hexdigest()

def known(file):
    import csv
    with (repo/'mutation-survivors.tsv').open() as stream:
        return {tuple(r[:4]) for r in csv.reader(stream,delimiter='\t') if len(r)>4 and r[4] and r[0]==file}

def reviewed(entry,file):
    bad=entry['survivors']
    got={(r['file'],r['line'],r['was'],r['became']) for r in bad if r['result']=='SURVIVED'}
    return (got==known(file) and len(got)==len(bad) and entry['refused']+len(bad)==entry['seeded']
            and entry['seeded']>0)

def prior(module,file,limit):
    if not (oracle/'mutations.json').is_file(): return None
    data=json.loads((oracle/'mutations.json').read_text())
    row=data.get(file)
    if not row or row.get('compiler_pin')!=evidence['compiler_pin']: return None
    if row.get('runner_sha256')!=runner_hash(): return None
    if row['input_sha256']!=fingerprint(module,file,limit): return None
    if not reviewed(row,file) or row['seeded']!=min(limit,row['possible']): return None
    return dict(row,retained=True)
