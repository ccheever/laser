"""Run with 'record' on fresh oracle/aabb.sh output, otherwise verify pinned inputs."""
import csv, hashlib, json, os, shutil, subprocess, sys, tempfile
from pathlib import Path

work = Path(os.environ['dir']) / 'aabb'
dest = Path('oracle/sweeps')
manifest = dest / 'aabb.json'
record = sys.argv[1:] == ['record']
def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

inputs = [Path(p) for p in ('oracle/aabb.sh', 'oracle/aabb_sweep.py', 'oracle/clang',
          'oracle/view_bounds.rs', 'oracle/view_bounds.lsrk', 'oracle/aabb_test.lsrk',
          'shared/aabb.lsrk', 'shared/view_bounds.lsrk')]
data = dict(compiler=os.environ['K_PIN'], seed=2, maximum=40, jobs=2,
            sources={str(p): sha(p) for p in inputs},
            replay={p: sha(work/p) for p in ('view.bin', 'before', 'after', 'view.lsrk')},
            sweeps={})
for name in ('aabb', 'view_bounds'):
    result = dest / (name + '.tsv')
    if record:
        with tempfile.TemporaryDirectory(dir=work) as tmp:
            root = Path(tmp)
            for p in ['aabb.lsrk', 'aabb_test.lsrk', 'before', 'after']:
                shutil.copy2(work/p, root/p)
            shutil.copy2('shared/view_bounds.lsrk', root)
            shutil.copy2('oracle/clang', root)
            run = 'export PATH="$PWD:$PATH"; '
            if name == 'aabb':
                run += '"$LASER" test aabb_test.lsrk'
            else:
                run += 'cat before view_bounds.lsrk after >view.lsrk && "$LASER" test view.lsrk'
            run += ' >check.log 2>&1'
            subprocess.run(['kmutate', name+'.lsrk', '--root', '.', '--fast', run,
                            '--run', run, '--seed', '2', '--max', '40', '--jobs', '2',
                            '--out', str((work/(name+'.tsv')).resolve())], cwd=root, check=True)
            shutil.copyfile(work/(name+'.tsv'), result)
    rows = list(csv.DictReader(result.open(), delimiter='\t'))
    assert rows and all(r['result']=='refused' for r in rows), rows
    data['sweeps'][name] = dict(refused=len(rows), sha256=sha(result))
if record:
    manifest.write_text(json.dumps(data, indent=2)+'\n')
assert data == json.loads(manifest.read_text()), 'Shared bounds sweep inputs changed'
print('Verified shared bounds sweeps', data['sweeps'])
