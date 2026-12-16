"""Fingerprint actual replay inputs, independently of Cargo or evidence collection."""
import re, ast, hashlib, json, os, platform, subprocess, sys
from pathlib import Path

def sha(data):
    return hashlib.sha256(data).hexdigest()

def prior(stem):
    """Undo an exact zero-context Git diff in bytes, without patch(1) fuzz.

    A zero-length range starts AFTER the numbered line. A nonempty
    range starts AT it. Verify both coordinates and the entire new side.
    """
    lines=Path(stem+'.lsrk').read_bytes().splitlines(keepends=True)
    diff=Path('oracle/sweep',stem+'.patch').read_bytes().splitlines(keepends=True)
    out=[]
    cursor=0
    i=4
    while i<len(diff):
        m=re.match(rb'@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@',diff[i])
        assert m, diff[i]
        a,n,b,k=map(int,m.groups(b'1'))
        start=b-int(k!=0)
        assert cursor<=start<=len(lines)
        out.extend(lines[cursor:start])
        assert len(out)==a-int(n!=0)
        i+=1
        for line in diff[i:i+n]:
            assert line.startswith(b'-')
            out.append(line[1:])
        i+=n
        assert diff[i:i+k]==[b'+'+line for line in lines[start:start+k]]
        cursor=start+k
        i+=k
    return b''.join(out+lines[cursor:])

def review_inputs():
    root=Path('oracle')
    files=[Path('mutation-survivors.tsv')]
    # The driver used by the samples moved intact behind a cache-default
    # wrapper. Verify both, preserving the original manifest and key.
    assert sha(Path('check.sh').read_bytes())==(root/'sweep/bootstrap.sha256').read_text().strip()
    # Review samples use the baseline and ledger. fast.corpus removes
    # later extensions from the per-file command.
    order=(root/'sweep/core.order').read_text()+'ledger.lsrk\n'
    assert Path('order').read_text().startswith(order)
    files+=list(Path('vendor').glob('*/*.lsrk'))
    files+=list(map(Path,order.splitlines()))
    files+=[root/name for name in ('private.lsrk','owners.lsrk','transition.lsrk','ledger.lsrk')]+list(root.glob('*.jsonl'))
    files+=list(root.glob('review*.*'))+list((root/'review').glob('*.*'))
    files+=[root/n for n in ('check.py','fast.py','replay.py','rows','wasm.js',
            'mutations.py','sweep/core.order','suite.py','tree.py')]
    result={str(f):sha(f.read_bytes()) for f in sorted(set(files))}
    result['types.lsrk']=sha(Path(os.getenv('POLICY_TYPES','../types.lsrk')).read_bytes())
    result['laser']=subprocess.check_output([os.environ['LASER'],'--version'],text=True).strip()
    result['check.sh']=sha((root/'run.sh').read_bytes())
    return result

def inputs(name):
    if name=='review': return review_inputs()
    if name=='wide':
        result=review_inputs()
        for f in ('order','wide.lsrk','oracle/wide.lsrk','oracle/sweep.sh','oracle/sweep/wide.tsv'):
            result[f]=sha(Path(f).read_bytes())
        return result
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
    result['check.sh']=sha((cache/'check.original.txt').read_bytes())
    if name in ('core','ledger'):
        # Earlier sweeps joined the pre-sequence parser. Recover those exact
        # bytes for provenance. A separate mandatory stamp checks today's parser.
        result['owners.lsrk']=sha(prior('owners'))
        if name=='core':
            result['oracle/sweep/owners.tsv']=sha((cache/'owners-original.tsv').read_bytes())
    else:
        result['oracle/sweep/core.order']=sha((cache/'core.order').read_bytes())
    if name!='transition':
        result['transition.lsrk']=sha(prior('transition'))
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
    if name not in ('review','wide') and (platform.system()!='Linux' or platform.machine()!='x86_64'):
        for key in ['LASER','LASER_LEAN_CHECK']:
            got.pop(key)
            expected.pop(key)
    assert got==expected,(name,[k for k in set(got)|set(expected) if got.get(k)!=expected.get(k)])
    return sha(p.read_bytes())

if __name__=='__main__':
    name=sys.argv[1]
    Path('oracle/sweep',name+'.json').write_text(json.dumps(inputs(name),sort_keys=True,indent=2)+'\n')
