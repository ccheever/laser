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
    counts = {s['seam']: [] for s in seams}
    seen = set()
    for row in read('shared/waiting.tsv'):
        path = row['rust_path']
        assert path not in seen and paths[path][0] == row['group'], path
        seen.add(path)
        names = row['seams'].split(',')
        assert len(names) == len(set(names))
        for name in names:
            counts[name].append(paths[path][1])
    assert set(paths)-seen == {'apple/tests/source_contract.rs','apple/src/no_std_rt.rs'}
    for s in seams:
        sizes = counts[s['seam']]
        assert (len(sizes), sum(sizes)) == (int(s['rows_waiting']), int(s['lines_waiting']))
    assert list(counts) == sorted(counts, key=lambda name: -sum(counts[name]))
    assert {p.stem for p in (root/'shared').glob('*.lsrk')} == set(counts)
    assert all(s['state']=='published' for s in seams)
    return list(counts), len(seen), sum(paths[p][1] for p in seen)

def prepare(name, mode):
    folder = base/mode/name
    if folder.exists(): shutil.rmtree(folder)
    folder.mkdir(parents=True)
    for source, dest in [('types.lsrk','types.lsrk'),('shared/'+name+'.lsrk',name+'.lsrk'),
                         ('oracle/shared/'+name+'.lsrk','client.lsrk'),
                         ('oracle/shared_mutant.py','mutant.py'),('oracle/wasm.js','wasm.js')]:
        shutil.copyfile(root/source, folder/dest)
    return folder

def sample(names):
    for name in names:
        if name not in [s['seam'] for s in read('SEAMS.tsv')]: raise ValueError(name)
        folder = prepare(name, 'samples')
        dest = folder.parent/(name+'.tsv')
        dest.unlink(missing_ok=True)
        run = subprocess.run(['kmutate',name+'.lsrk','--root','.', '--run','python3 -B mutant.py',
                              '--max','12','--seed','1','--jobs','2','--timeout','90','--out',dest], cwd=folder)
        rows = read(dest)
        assert run.returncode in (0,1) and rows
        assert all(row['result'] in ('refused','SURVIVED') for row in rows)
        print(name, len(rows), 'trials', flush=True)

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
        results[name] = dict(native=result, wasm=result['passed'],
                             sha256=hashlib.sha256((folder/(name+'.lsrk')).read_bytes()).hexdigest())
    return dict(modules=results, waiting_paths=paths, waiting_lines=lines)

if __name__ == '__main__':
    if sys.argv[1:2] == ['mutate'] and sys.argv[2:]: sample(sys.argv[2:])
    elif len(sys.argv)==1: print(json.dumps(check()))
    else: sys.exit('usage: python3 -B oracle/seams.py [mutate changed_module ...]')
