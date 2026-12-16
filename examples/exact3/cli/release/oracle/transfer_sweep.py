"""Recheck a transfer only when the implementation, inputs or compiler change."""
import csv
import hashlib
import importlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

sys.path.insert(0, 'oracle')
from sweep import fragment


def prepare(name, w):
    oracle = Path('release/oracle')
    module = importlib.import_module('vectors_' + name)
    body = Path('release', name + '.lsrk')
    src = body.read_text()
    shutil.copy(body, w)
    shutil.copy('shared/cli_transfers.lsrk', w)
    prefix = ''
    for source, functions in [
        ('manual/words', 'xcli_copy'),
        ('parse/line', 'xcli_p_set'),
        ('parse/output', 'xcli_p_u xcli_p_b xcli_p_s xcli_p_close'),
    ]:
        for fn in functions.split():
            prefix += fragment(source + '.lsrk', fn)
    if hasattr(module, 'prefix'):
        prefix = module.prefix(w, prefix)
    (w / 'prefix').write_text(prefix)
    tests = module.replay(oracle)
    (w / 'vectors').write_text(tests)
    (w / 'fast').write_text(tests.split('// Extended checks')[0])
    digest = hashlib.sha256(os.environ['K_PIN'].encode())
    inputs = sorted(w.iterdir()) + [Path(__file__), Path(module.__file__), oracle/'sweep.py',
                                     Path('oracle/replay.py')]
    for f in inputs:
        digest.update(f.name.encode() + b'\0' + f.read_bytes())
    return digest.hexdigest()


def sweep(name):
    root = Path('release').resolve()
    tsv = root / (name + '-mutations.tsv')
    cache = root / (name + '-sweep.json')
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
        w = Path(tmp)
        digest = prepare(name, w)
        data = json.loads(cache.read_text()) if cache.exists() else {}
        command = ('if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
                   f'head -1 {name}.lsrk > check.lsrk && cat prefix >> check.lsrk && '
                   f'tail -n +2 {name}.lsrk >> check.lsrk && cat vectors >> check.lsrk && '
                   '"$LASER" test check.lsrk --pilot-fuel 200000000 --native-timeout-ms 3600000 --json')
        fast = command.replace('cat vectors', 'cat fast')
        if data.get('sha256') != digest or not tsv.exists():
            p = subprocess.run(['kmutate', name + '.lsrk', '--root', '.', '--max', '40',
                                '--jobs', '2', '--fast', fast, '--run', command, '--out', tsv], cwd=w)
            assert p.returncode in (0, 1)
            data = dict(compiler=os.environ['K_PIN'], sha256=digest, fast=fast, command=command,
                        table=hashlib.sha256(tsv.read_bytes()).hexdigest())
            cache.write_text(json.dumps(data, indent=2) + '\n')
        assert data['table'] == hashlib.sha256(tsv.read_bytes()).hexdigest()
        with tsv.open() as f:
            rows = list(csv.DictReader(f, delimiter='\t'))
        assert rows and all(row['result'] in ('refused', 'SURVIVED') for row in rows)
        key = lambda r: [r[k] for k in ('file','line','was','became')]
        survivors = [key(row) for row in rows if row['result']=='SURVIVED']
        with (root / 'mutation-survivors.tsv').open() as f:
            reasons = [key(r) for r in csv.DictReader(f, delimiter='\t')
                       if r['file']==name+'.lsrk' and r['reason']]
        assert survivors == reasons, survivors
        print(name, 'refused', len(rows)-len(survivors), 'equivalent', len(survivors), flush=True)
        return dict(**data, refused=len(rows)-len(survivors), equivalent=survivors)


if __name__ == '__main__':
    sweep(sys.argv[1])
