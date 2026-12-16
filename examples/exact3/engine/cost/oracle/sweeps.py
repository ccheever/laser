"""Bind a sweep to its compiler, dependencies, vector renderer and exact test closure."""
from pathlib import Path
import hashlib, json, os, re, shutil, sys

root=Path(os.environ['CARGO_TARGET_DIR'])/'ec-faults'
db=Path('oracle/sweeps.json')
def sha(data):
    return hashlib.sha256(data).hexdigest()

def names(src):
    return re.findall(r'(?m)^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',src)

def graph(src):
    src=src.replace('@export_abi\n','')
    assert len(names(src))==len(set(names(src))), 'duplicate declaration'
    parts=re.split(r'(?m)(?=^(?:pub )?(?:fn|const|record|sum|owner) )',src)
    defs={names(p)[0]:p for p in parts if names(p)}
    deps={n:set(re.findall(r'\b\w+\b',p)) & defs.keys() for n,p in defs.items()}
    def closure(todo):
        todo=list(todo)
        seen=set()
        while todo:
            n=todo.pop()
            if n not in seen:
                seen.add(n)
                todo.extend(deps[n])
        return seen
    return defs,deps,closure

def selection(src,name):
    defs,deps,closure=graph(src)
    module=set(names(Path(name).read_text()))
    tests=[n for n in defs if n.startswith('test_ec_') and closure([n]) & module]
    assert tests, name
    return defs,deps,closure,tests

def files(paths):
    return sha(json.dumps({str(f):sha(f.read_bytes()) for f in paths},sort_keys=True).encode())

def inputs(name):
    src=(Path(os.environ['EC_DIR'])/'replay.lsrk').read_text()
    defs,deps,closure,tests=selection(src,name)
    # Include every transitive helper actually compiled by faults.py.
    used=closure(tests)
    if name=='text.lsrk': used.update(closure(['ec_bodies']))
    scripts=['faults.py','sweeps.py','km.sh','replay.py','wasm.js']
    return dict(compiler_pin=os.environ['K_PIN'],source_sha256=sha(Path(name).read_bytes()),
                vendor_sha256=files(Path('vendor').rglob('*.*')),
                scripts_sha256=files([Path('modules')]+[Path('oracle')/f for f in scripts]),
                vectors_sha256=files([Path('oracle/vectors.jsonl'),Path('oracle/host.jsonl')]),
                tests=sorted(tests),
                rendered_sha256=sha(''.join(p for n,p in defs.items() if n in used).encode()))

def cached(name):
    prior=json.loads(db.read_text()).get(name) if db.exists() else None
    if prior and all(prior.get(k)==v for k,v in inputs(name).items()):
        return prior

if __name__=='__main__':
    action,*names_in=sys.argv[1:]
    current=json.loads(db.read_text()) if db.exists() else {}
    for name in names_in:
        path=Path('oracle/sweeps')/(name+'.tsv')
        if action=='reuse':
            old=cached(name)
            if not old: sys.exit(1)
            assert sha(path.read_bytes())==old['tsv_sha256']
            print('retained',name,old['compiler_pin'])
        elif action=='record':
            raw=root/(name+'.tsv')
            stamp=json.loads((root/(name+'.inputs')).read_text())
            assert inputs(name)==stamp, 'inputs changed during sweep'
            current[name]=dict(**stamp,tsv_sha256=sha(raw.read_bytes()))
            shutil.copyfile(raw,path)
        elif action=='stamp':
            (root/(name+'.inputs')).write_text(json.dumps(inputs(name)))
        else:
            raise ValueError(action)
    if action=='record':
        db.write_text(json.dumps(current,sort_keys=True,indent=2)+'\n')
