"""Reproduce the sample on demand. Check its inputs on every full or K run."""
import csv
import json
import os
from pathlib import Path
import runpy
import subprocess as sp
import tempfile

from sweeps import hashes, runner

folder = Path('validation/oracle')
source = 'validation/verdict.lsrk'
table = folder / 'category-mutations.tsv'
manifest = folder / 'category-mutations.json'
command = ['kmutate', source, '--root', '.', '--fast', './validation/check.sh mutate',
           '--run', './validation/check.sh replay', '--max', '40', '--jobs', '1',
           '--timeout', '180']


def inputs():
    spec = runpy.run_path(str(folder / 'spec.py'))
    files = [Path(f).resolve() for f in [*spec['providers'], 'shared.lsrk', 'oracle/category_sample.py']]
    files.extend(Path('vendor/base').resolve().glob('*.lsrk'))
    return dict(compiler=os.environ['K_PIN'], exact3=os.environ['EXACT3_PIN'], command=command,
                files={**runner('validation', 'validation'), **hashes(files)})


def validate(result):
    with result.open() as stream:
        rows = list(csv.DictReader(stream, delimiter='\t', quoting=csv.QUOTE_NONE))
    assert len(rows) == 40
    lines = Path(source).read_text().splitlines()
    with Path('mutation-survivors.tsv').open() as stream:
        documented = {(r['file'], r['line'], r['was'], r['became'])
                      for r in csv.DictReader(stream, delimiter='\t', quoting=csv.QUOTE_NONE)
                      if r['reason'].strip() and r['file'] == source}
    survived = set()
    for row in rows:
        key = tuple(row[f] for f in ('file', 'line', 'was', 'became'))
        assert row['file'] == source, key
        assert row['source'].strip() == lines[int(row['line']) - 1].strip(), row
        if row['result'] == 'SURVIVED':
            survived.add(key)
        else:
            assert row['result'] == 'refused', row
    assert survived == documented, (survived, documented)
    return len(survived)


def check_sample():
    current = inputs()
    if os.environ.get('DT_REFRESH_SWEEPS') == '1':
        with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as work:
            result = Path(work) / table.name
            trial = sp.run([*command, '--out', result])
            count = validate(result)
            assert trial.returncode == int(bool(count))
            assert current == inputs(), 'sample inputs changed during run'
            table.write_bytes(result.read_bytes())
            current['result'] = hashes([table.resolve()])
            manifest.write_text(json.dumps(current, indent=2) + '\n')
    else:
        current['result'] = hashes([table.resolve()])
        if json.loads(manifest.read_text()) != current:
            raise RuntimeError('Stale validation sample. Run DT_REFRESH_SWEEPS=1 python3 -B oracle/category_sample.py')
        count = validate(table)
    print('validation sample:', 40-count, 'refused,', count, 'documented survivors', flush=True)


if __name__ == '__main__':
    check_sample()
