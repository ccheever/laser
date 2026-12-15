"""Run the full seeded mutation sample in disposable, self-contained trees."""
import csv
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter='\t', quoting=csv.QUOTE_NONE))


def stage(src, root, files):
    # Materialize symlinks. kmutate must edit the copy the runner reads.
    plan = root / 'plan'
    num = root / 'num'
    for part in ['types', 'entry', 'vendor/base/text', 'reader', 'writer', 'debug', 'pool']:
        filename = part + '.lsrk'
        (plan / filename).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(src.parent / filename, plan / filename)
    values = plan / 'values'
    (values / 'oracle/adapter').mkdir(parents=True)
    for file in [*files, 'order', 'oracle/replay.py']:
        shutil.copyfile(src / file, values / file)
    for pattern in ['*.lsrk', '*.bin.gz']:
        for p in (src / 'oracle').glob(pattern):
            shutil.copyfile(p, values / 'oracle' / p.name)
    shutil.copytree(src / 'vendor/num', num)
    for file in ['tests.lsrk', 'replay.py']:
        shutil.copyfile(src / 'oracle/num' / file, num / file)
    base = (plan / 'vendor/base/text.lsrk').read_text()
    (num / 'base.lsrk').write_text(base[base.index('// Low word is the scalar'):base.index('// Case data')])
    return plan, num


def sample(src, work):
    files = (src / 'order').read_text().split() + ['oracle/adapter/owner.lsrk']
    manifest = rows(src / 'oracle/kmutate.tsv')
    assert [r['file'] for r in manifest] == files
    expected = rows(src / 'mutation-survivors.tsv')
    assert all(row['reason'].strip() for row in expected)
    assert set(row['file'] for row in expected) <= set(files)
    stats = {}
    out = work / 'mutations'
    out.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=work, prefix='sampling.') as tmp:
        plan, num = stage(src, Path(tmp), files)
        for row in manifest:
            name = row['file']
            if name.startswith('num_'):
                root, file, command = num, name[4:], 'python3 replay.py'
                assert (src / name).read_bytes() == (num / file).read_bytes()
            else:
                root, file, command = plan, 'values/' + name, 'python3 values/oracle/replay.py'
            report = out / (Path(name).stem + '.tsv')
            report.unlink(missing_ok=True)
            args = ['kmutate', file, '--root', '.', '--seed', '1', '--max', '40',
                    '--jobs', '2', '--run', command, '--out', str(report)]
            print('sampling', name, flush=True)
            r = subprocess.run(args, cwd=root, stdout=subprocess.PIPE,
                               stderr=subprocess.STDOUT, text=True)
            report.with_suffix('.log').write_text(r.stdout)
            if not report.exists() or r.returncode not in (0, 1):
                raise RuntimeError(f'{name}: {r.stdout[-1200:]}')
            faults = rows(report)
            accepted = sorted((f['line'], f['was'], f['became']) for f in faults
                              if f['result'] == 'SURVIVED')
            allowed = sorted((f['line'], f['was'], f['became']) for f in expected
                             if f['file'] == name)
            refused = sum(f['result'] == 'refused' for f in faults)
            if (len(faults) != int(row['sample']) or refused != int(row['refused'])
                    or len(accepted) != int(row['equivalent']) or accepted != allowed
                    or refused + len(accepted) != len(faults)
                    or r.returncode != int(bool(accepted))):
                raise RuntimeError(f'{name}: {r.stdout[-1500:]} expected {allowed}, got {accepted}')
            stats[name] = dict(sample=len(faults), refused=refused, equivalent=len(accepted),
                               command=args[:-1]+['$WORK/mutations/'+report.name],
                               exit=r.returncode, runner='num' if root == num else 'plan')
            print('sampled', name, len(faults), 'refused', refused, 'equivalent', len(accepted), flush=True)
    return dict(files=stats, sample=sum(r['sample'] for r in stats.values()),
                refused=sum(r['refused'] for r in stats.values()),
                equivalent=sum(r['equivalent'] for r in stats.values()),
                survivor_sha256=hashlib.sha256((src / 'mutation-survivors.tsv').read_bytes()).hexdigest())
