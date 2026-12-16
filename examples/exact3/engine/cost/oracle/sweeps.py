"""Bind prior kmutate observations to source and rendered vector tests.

Hash each module's own tests (direct calls in the generated replay).
The actual sweep also runs transitive users via faults.py. Capture their
existing bodies too so deleting or editing one invalidates the record.
"""
import hashlib, json, os, re, sys
from pathlib import Path

root = Path(os.environ['CARGO_TARGET_DIR'])/'ec-faults'
db = Path('oracle/sweeps.json')
def sha(data):
    return hashlib.sha256(data).hexdigest()

def names(text):
    return re.findall(r'(?m)^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',text)

def inputs(name, prior):
    k = Path(name).read_bytes()
    module = set(names(k.decode()))
    src = (Path(os.environ['EC_DIR'])/'replay.lsrk').read_text().replace('@export_abi\n','')
    parts = re.split(r'(?m)(?=^(?:pub )?(?:fn|const|record|sum|owner) )',src)
    defs = {names(p)[0]:p.strip() for p in parts if names(p)}
    deps = {n:set(re.findall(r'\b\w+\b',p)) & defs.keys() for n,p in defs.items()}
    uses = set(module)
    while True:
        extra={n for n,d in deps.items() if uses & d} - uses
        if not extra: break
        uses.update(extra)
    tests = {n for n in uses if n.startswith('test_ec_')}
    if prior:
        # A new test mentioning a shared sentinel (e.g. EC_SHORT) does
        # not exercise its defining module's functions.
        direct = {n for n in module if not defs[n].startswith(('const ', 'pub const '))}
        tests = set(prior['tests']) | {n for n in tests if deps[n] & direct}
    assert tests
    selected = {n:defs.get(n) for n in sorted(tests)}
    return dict(source_sha256=sha(k),tests=sorted(tests),
                rendered_sha256=sha(json.dumps(selected).encode()))

def cached(name):
    prior = json.loads(db.read_text()).get(name) if db.exists() else None
    if prior and all(prior[k]==v for k,v in inputs(name,prior).items()):
        return prior

if __name__=='__main__':
    action,name,*rest=sys.argv[1:]
    if action=='reuse':
        old=cached(name)
        if not old: sys.exit(1)
        assert sha((Path('oracle/sweeps')/(name+'.tsv')).read_bytes()) == old['tsv_sha256']
        print('retained',name,old['compiler_pin'])
    elif action=='record':
        current=json.loads(db.read_text()) if db.exists() else {}
        current[name]=dict(**inputs(name,None),compiler_pin=rest[0],
                           tsv_sha256=sha((root/(name+'.tsv')).read_bytes()))
        db.write_text(json.dumps(current,sort_keys=True,indent=2)+'\n')
    else:
        raise ValueError(action)
