"""Fingerprint actual replay inputs, independently of Cargo or evidence collection."""
import ast, hashlib, json, os, platform, subprocess, sys
from pathlib import Path

def sha(data):
    return hashlib.sha256(data).hexdigest()

def inputs(name):
    cache=Path('oracle/sweep')
    original=Path('oracle/baseline.json')
    order=(cache/'core.order').read_text()
    assert Path('order').read_text().startswith(order)
    files=list(map(Path,order.splitlines()))
    tests=['rows','pieces.jsonl','owners.jsonl','private.lsrk','replay.py','wasm.js','mutations.py']
    if name=='core':
        tests.extend('sweep/'+p.stem+'.tsv' for p in files if p.parent==Path('.'))
        tests+=['sweep/core.order']
    else:
        files.append(Path(name+'.lsrk'))
        tests+=[name+'.lsrk','sweep/'+name+'.tsv','sweep.sh','fast.py']
    if name=='transition':
        tests+=['seed.py','sweep/transition-named.json','sweep/transition.patch']
    if name=='owners':
        tests+=['seed.py','sweep/owners-named.json','sweep/owners.patch']
    files+=list(Path('vendor').glob('*/*.lsrk'))+[Path('check.sh')]
    files+=[Path('oracle')/n for n in tests]
    result={str(f):sha(f.read_bytes()) for f in sorted(set(files))}
    if name in ('core','ledger'):
        # Earlier sweeps joined the pre-sequence parser. Recover those exact
        # bytes for provenance. A separate mandatory stamp checks today's parser.
        result['owners.lsrk']=sha(subprocess.check_output(
            ['patch','-t','-s','-R','-o','-','owners.lsrk',cache/'owners.patch']))
        if name=='core':
            result['oracle/sweep/owners.tsv']=sha((cache/'owners-original.tsv').read_bytes())
    else:
        result['oracle/sweep/core.order']=sha((cache/'core.order').read_bytes())
    if name!='transition':
        result['transition.lsrk']=sha(subprocess.check_output(
            ['patch','-t','-s','-R','-o','-','transition.lsrk',cache/'transition.patch']))
        if name=='core':
            result['oracle/sweep/transition.tsv']=sha((cache/'transition-original.tsv').read_bytes())
    result['types.lsrk']=sha(Path(os.getenv('POLICY_TYPES','../types.lsrk')).read_bytes())
    # These are the only functions invoked by the original "fault" command.
    # Exclude collection, unrelated Rust-suite commands and their imports.
    script=Path('oracle/check.py').read_text()
    if name not in ('core','ledger'):
        result['check.py/replay driver']=sha(script[script.index('source=stage()'):script.index('ev=dict(')].encode())
    if name=='transition':
        result['check.py/transition']=sha(script[script.index("if os.getenv('POLICY_SAMPLE','transition')"):script.index('source=stage()')].encode())
    for f in ast.parse(script).body:
        if isinstance(f,ast.FunctionDef) and f.name in ['run','stage','literal','replay','wasm']:
            result['check.py/'+f.name]=sha(ast.get_source_segment(script,f).encode())
    result['laser']=subprocess.check_output([os.environ['LASER'],'--version'],text=True).strip()
    if name=='core':
        baseline=json.loads(original.read_text())
        assert baseline['laser']==result['laser']
        result['named']=sha(json.dumps(baseline['refused']).encode())
    for key in ['LASER','LASER_LEAN_CHECK']:
        result[key]=sha(Path(os.environ[key]).read_bytes())
    return result

def verify(name):
    p=Path('oracle/sweep',name+'.json')
    got=inputs(name)
    expected=json.loads(p.read_text())
    # Executable hashes are host-specific. Always compare Laser's complete
    # git and source identity, including on the other integration target.
    if platform.system()!='Linux' or platform.machine()!='x86_64':
        for key in ['LASER','LASER_LEAN_CHECK']:
            got.pop(key)
            expected.pop(key)
    assert got==expected,(name,[k for k in set(got)|set(expected) if got.get(k)!=expected.get(k)])
    return sha(p.read_bytes())

if __name__=='__main__':
    name=sys.argv[1]
    Path('oracle/sweep',name+'.json').write_text(json.dumps(inputs(name),sort_keys=True,indent=2)+'\n')
