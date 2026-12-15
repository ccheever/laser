"""Replay committed data without a Rust tree, then independently rebuild its oracle."""
import csv
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import statistics
import subprocess
import sys
import tempfile

env = os.environ
laser = env['LASER']
work = Path(tempfile.mkdtemp(prefix='vfy-',dir=env['TMPDIR'])).resolve()
program = work/'verifier.lsrk'
tests = work/'replay.lsrk'
vector_file = Path('oracle/vectors.jsonl')
sources = ['vendor/base/digest.lsrk','canonical.lsrk']

def literal(data):
    return 'b"' + ''.join('\\x%02x' % x for x in data) + '"'

def join():
    src = '\n'.join(Path(p).read_text().expandtabs(2) for p in sources)
    names = re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',src,re.M)
    assert len(names)==len(set(names))
    program.write_text(src)
    vectors = vector_file.read_text().splitlines()
    with tests.open('w') as stream:
        print(src,Path('oracle/tests.lsrk').read_text(),sep='\n',file=stream)
        for i,row in enumerate(vectors):
            core,key,force,expected,digest = json.loads(row)
            print('@export_abi',file=stream)
            print(f'pub fn test_vfy_case_{i}() -> bool:',file=stream)
            print(f'  return vfy_compare(core: {literal(core)}, present: {str(key is not None).lower()}, '
                  f'key: {literal(key or [])}, force: {str(force).lower()}, expected: {literal(expected)}, '
                  f'sha: {literal(digest)})',file=stream)
    return len(vectors)

def command(*args):
    return subprocess.check_output(args,text=True).strip()

def run_json(*args):
    result = json.loads(command(laser,*args,'--json'))
    assert result['ok'],result
    return result

def build(path,wasm):
    args = ['--target=wasm32','-o',work/'verify.wasm'] if wasm else [
        '--emit-abi',work/'abi','--static-lib',work/'libvfy.a']
    r = run_json('build',path,'--release','--lean',*args)
    assert r['verification_mode']=='lean4' and r['lean_approved']>0
    return {k:r[k] for k in ('lean_approved','lean_total','checks_emitted','verification_mode')}

def test():
    r = run_json('test',tests)
    assert r['passed']>0 and not r['failed'] and not r['fuel_exhausted']
    assert set(r['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    return {k:r[k] for k in ('passed','failed','fuel_exhausted','arms')}

def benchmark():
    rows = [list(map(int,row.split())) for row in command(work/'reference','bench').splitlines()]
    delta = sorted(100*(k/r-1) for r,k,_ in rows)
    data = dict(columns=['rust_ns','k_ns','rust_control_ns'],pairs=rows,
                median_percent=statistics.median(delta),interval_percent=[delta[5],delta[15]],
                control_percent=statistics.median(100*(c/r-1) for r,_,c in rows))
    print(json.dumps(data,indent=2))
    Path('bench.json').write_text(json.dumps(data,indent=2)+'\n')

def main(mode):
    n = join()
    if mode=='replay':
        print(test())
        return
    native=build(program,False)
    if mode=='bench':
        subprocess.run(['python3','oracle/cargo.py',work],check=True)
        benchmark()
        return
    results=test()
    wasm=build(program,True)
    build(tests,True)
    count=int(command('node','oracle/wasm.js',work/'verify.wasm'))
    assert count==results['passed']
    subprocess.run(['python3','oracle/cargo.py',work],check=True)
    generated=subprocess.check_output([work/'reference'])
    assert generated==vector_file.read_bytes(),'Rust vector drift'
    print('Rust vectors',n,flush=True)
    mutations=list(csv.DictReader(open('oracle/canonical.tsv'),delimiter='\t'))
    assert mutations and all(row['result']=='refused' for row in mutations)
    old=tests.read_text()
    tests.write_text(old.replace('if force:', 'if true:',1))
    mutant=subprocess.run([laser,'test',tests,'--json'],capture_output=True,text=True)
    assert mutant.returncode and json.loads(mutant.stdout)['failed']>0,mutant.stdout[:300]
    tests.write_text(old)
    rows=list(csv.DictReader(open('coverage.csv')))
    tree=Path(env['RUST_TREE'])
    files={str(p.relative_to(tree)) for folder in ['src','tests']
           for p in (tree/'session/verify'/folder).rglob('*.rs')
           if next(d for d in p.parents if (d/'Cargo.toml').exists())==tree/'session/verify'}
    assert len(rows)==len(files) and files=={r['rust_path'] for r in rows}
    for row in rows:
        assert len((tree/row['rust_path']).read_bytes().splitlines())==int(row['rust_lines'])
    evidence=dict(compiler=env['K_PIN'],rust_pin=env['EXACT3_PIN'],rustc=command('rustc','--version'),
                  host=platform.platform(),source_sha256=hashlib.sha256(program.read_bytes()).hexdigest(),
                  rung1={'laser build --release --lean':native,'laser build --target=wasm32 --release --lean':wasm},
                  rung2={'laser test':results,'node oracle/wasm.js':count,
                         'python3 oracle/cargo.py + reference':n,'forced_digest_mutant_refused':True,'archived_kmutate':len(mutations)},rung3=None)
    print(evidence)
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

main(sys.argv[1] if len(sys.argv)>1 else 'check')
