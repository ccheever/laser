"""Test each published Apple seam from a different K module."""
import csv, hashlib, json, os, shutil, subprocess, sys
from pathlib import Path

root = Path(__file__).resolve().parents[1]
base = Path(os.environ['CARGO_TARGET_DIR']).resolve()/'apple-shared'
laser = os.environ['LASER']

def read(path):
    with (root/path).open() as f:
        return list(csv.DictReader(f, delimiter='\t'))

def inventory():
    groups = read('GROUPS.tsv')
    paths = {}
    for group in groups:
        name = group['group']
        with (root/('' if name == 'lead' else name)/'coverage.csv').open() as f:
            for row in csv.DictReader(f):
                if row['status'] in ('partial','untouched'):
                    paths[row['rust_path']] = (name, int(row['rust_lines']))
    seams = read('SEAMS.tsv')
    assert list(seams[0])==['seam','kind','rows waiting','lines waiting','state']
    owners = {s['seam']:s['module'] for s in read('shared/owners.tsv')}
    assert len(seams)==len(owners) and {s['seam'] for s in seams}==set(owners)
    waiting = {}
    sizes = []
    for item in seams:
        assert item['kind'] in ('storage','payload','map','object','callback')
        assert item['state'] in ('open','published','adopted')
        refs = item['rows waiting'].split(',') if item['rows waiting'] else []
        assert refs==sorted(set(refs)) and (refs or item['state']=='adopted')
        sizes.append(sum(paths[path][1] for path in refs))
        assert sizes[-1]==int(item['lines waiting']), item['seam']
        for path in refs:
            waiting.setdefault(path,set()).add(owners[item['seam']])
    assert sizes==sorted(sizes,reverse=True)
    seen = set()
    for row in read('shared/waiting.tsv'):
        path = row['rust_path']
        assert path not in seen and paths[path][0] == row['group'], path
        seen.add(path)
        assert row['seams'].split(',') == sorted(waiting[path]), path
    assert seen==set(waiting)
    external = {'apple/tests/source_contract.rs','apple/src/no_std_rt.rs','apple/tests/ascii_measure.rs',
                'apple/src/mac_markdown.rs','apple/src/settings/tests.rs'}
    assert set(paths)-seen == external
    names = list(dict.fromkeys(owners[s['seam']] for s in seams))
    assert {p.stem for p in (root/'shared').glob('*.lsrk')} == set(names)
    return names, len(seen), sum(paths[p][1] for p in seen)

def prepare(name, mode):
    folder = base/mode/name
    if folder.exists(): shutil.rmtree(folder)
    folder.mkdir(parents=True)
    for source, dest in [('types.lsrk','types.lsrk'),('shared/'+name+'.lsrk',name+'.lsrk'),
                         ('shared/tests/'+name+'.lsrk','client.lsrk'),
                         ('oracle/shared_mutant.py','mutant.py'),('oracle/wasm.js','wasm.js')]:
        shutil.copyfile(root/source, folder/dest)
    return folder

def gesture_sample(cwd):
    # Use the group's existing cache format and runner. Recompute its
    # fingerprints in the disposable copy before staging the exact TSVs.
    # No group file is rewritten, even in the clone.
    import runpy
    record=json.loads((root/'gestures/evidence.json').read_text())
    assert record['rust_pin']==os.environ['EXACT3_PIN']
    replay=record['rung2']
    cache=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'apple-gestures/sweeps'
    cache.mkdir(exist_ok=True,parents=True)
    before=Path.cwd()
    try:
        os.chdir(cwd)
        audit=runpy.run_path('oracle/mutations.py')
        names=audit['names']
        assert set(names)==set(replay['mutations'])==set(replay['mutation_provenance'])
        for name in names:
            meta=replay['mutation_provenance'][name]
            key=audit['fingerprint'](name)
            lines=replay['mutations'][name]
            raw='\n'.join(lines)+'\n'
            assert meta['seed']==audit['seed'] and meta['limit']==audit['limit']
            assert meta['inputs']==key and meta['result']==audit['digest'](raw.encode()), name
            assert len(lines)==meta['limit']+1
            assert all(row.split('\t')[0]==name+'.lsrk' and row.split('\t')[5]=='refused'
                       for row in lines[1:])
            (cache/(key+'.json')).write_text(json.dumps(dict(meta,tsv=raw)))
    finally:
        os.chdir(before)
    return dict(reused=True,files=replay['mutation_provenance'])

def digest(folder):
    return {f.name:hashlib.sha256(f.read_bytes()).hexdigest() for f in sorted(folder.iterdir())
            if f.suffix in ('.lsrk','.py','.js')}

def save_sample(name):
    folder = base/'samples'/name
    dest = root/'oracle/shared'/(name+'.json')
    rows = read(folder.parent/(name+'.tsv'))
    assert len(rows)==12 and all(row['result']=='refused' for row in rows)
    evidence = dict(compiler=os.environ['K_PIN'], inputs=digest(folder), seed=1, trials=rows)
    dest.write_text(json.dumps(evidence,indent=2)+'\n')

def sample(names):
    for name in names:
        if name not in [s['module'] for s in read('shared/owners.tsv')]: raise ValueError(name)
        folder = prepare(name, 'samples')
        dest = folder.parent/(name+'.tsv')
        dest.unlink(missing_ok=True)
        run = subprocess.run(['kmutate',name+'.lsrk','--root','.', '--run','python3 -B mutant.py',
                              '--max','12','--seed','1','--jobs','2','--timeout','90','--out',dest], cwd=folder)
        rows = read(dest)
        assert run.returncode in (0,1) and rows
        assert all(row['result'] in ('refused','SURVIVED') for row in rows)
        print(name, len(rows), 'trials', flush=True)
        save_sample(name)

def check():
    names, paths, lines = inventory()
    results = {}
    for name in names:
        folder = prepare(name, 'checks')
        env = dict(os.environ)
        if sys.platform == 'darwin': env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
        result = json.loads(subprocess.check_output([laser,'test','client.lsrk','--json'], cwd=folder, env=env))
        assert result['ok'] and result['passed'] == (folder/'client.lsrk').read_text().count('pub fn test_apple_') > 0
        result.pop('elapsed_ms',None)
        subprocess.run([sys.executable,'-B','mutant.py'], cwd=folder, check=True)
        sample = json.loads((root/'oracle/shared'/(name+'.json')).read_text())
        assert sample['inputs']==digest(folder), 'Resample edited module '+name
        assert len(sample['trials'])==12 and all(t['result']=='refused' for t in sample['trials'])
        results[name] = dict(native=result, wasm=result['passed'],
                             sampled_on=sample['compiler'], refused=len(sample['trials']),
                             sha256=hashlib.sha256((folder/(name+'.lsrk')).read_bytes()).hexdigest())
    return dict(modules=results, waiting_paths=paths, waiting_lines=lines)

if __name__ == '__main__':
    if sys.argv[1:2] == ['mutate'] and sys.argv[2:]: sample(sys.argv[2:])
    elif len(sys.argv)==1: print(json.dumps(check()))
    else: sys.exit('usage: python3 -B oracle/seams.py [mutate changed_module ...]')
