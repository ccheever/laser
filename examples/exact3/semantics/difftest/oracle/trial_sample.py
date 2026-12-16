"""Check the trial parsers’ fixed-size mutation sample and all its replay inputs."""
import csv
import json
import os
from pathlib import Path
import subprocess as sp
import tempfile

from sweeps import hashes, runner

source = Path('commands/trials.lsrk')
table = Path('commands/oracle/trials-stream.tsv')
manifest = table.with_suffix('.json')
command = ['kmutate', str(source), '--root', '.', '--fast', './commands/check.sh mutate',
           '--run', './commands/check.sh replay', '--max', '40', '--jobs', '1', '--timeout', '180']


def inputs():
    files = [Path('compare/gate.lsrk'), Path('shared.lsrk'), Path(__file__), *Path('vendor/base').glob('*.lsrk')]
    return dict(compiler=os.environ['K_PIN'], exact3=os.environ['EXACT3_PIN'], command=command,
                files={**runner('commands', 'commands'), **hashes(p.resolve() for p in files)})


def validate(result):
    with result.open() as stream:
        rows = list(csv.DictReader(stream, delimiter='\t', quoting=csv.QUOTE_NONE))
    assert len(rows) == 40
    with Path('mutation-survivors.tsv').open() as stream:
        reasons = {(r['line'], r['was'], r['became']) for r in csv.DictReader(stream, delimiter='\t')
                   if r['file'] == str(source) and r['reason'].strip()}
    lines = source.read_text().splitlines()
    survivors = set()
    for r in rows:
        assert r['file'] == str(source) and lines[int(r['line'])-1].strip() == r['source'].strip(), r
        if r['result'] == 'SURVIVED':
            survivors.add((r['line'], r['was'], r['became']))
        else:
            assert r['result'] == 'refused', r
    assert survivors == reasons, (survivors, reasons)
    return len(survivors)


def check_sample():
    current = inputs()
    if os.environ.get('DT_REFRESH_SWEEPS') == '1':
        with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as work:
            result = Path(work) / table.name
            trial = sp.run([*command, '--out', result])
            count = validate(result)
            assert trial.returncode == int(bool(count)) and current == inputs()
            table.write_bytes(result.read_bytes())
            current['result'] = hashes([table.resolve()])
            manifest.write_text(json.dumps(current, indent=2) + '\n')
    else:
        current['result'] = hashes([table.resolve()])
        if json.loads(manifest.read_text()) != current:
            raise RuntimeError('Stale trials sample. Run DT_REFRESH_SWEEPS=1 python3 -B oracle/trial_sample.py')
        count = validate(table)
    print('trials sample:', 40-count, 'refused,', count, 'documented survivors', flush=True)


if __name__ == '__main__':
    check_sample()
