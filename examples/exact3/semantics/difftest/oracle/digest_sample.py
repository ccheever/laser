"""Audit the bounded sample of incremental gate hashing before the group replay."""
import csv
import json
import os
from pathlib import Path
import subprocess as sp
import tempfile

from sweeps import hashes, imports

folder = Path('compare/oracle')
source = Path('compare/digest_piece.lsrk')
table = folder / 'digest-stream.tsv'
manifest = table.with_suffix('.json')
fast = './compare/oracle/mutate.sh gate'
command = ['kmutate', str(source), '--root', '.', '--fast', fast,
           '--run', fast + ' replay', '--max', '40', '--jobs', '1', '--timeout', '180']


def inputs(work):
    paths = [folder / f for f in ('gate.hex', 'gate_replay.lsrk', 'mutate.sh', 'stage.py', 'replay.py')]
    paths += [Path('oracle') / f for f in ('test_report.py', 'wasm.js', 'digest_sample.py', 'sweeps.py')]
    paths += [Path('compare') / f for f in ('stream.lsrk','gate.lsrk','directory.lsrk')]
    paths += [Path('vendor/base') / f for f in ('text.lsrk','codec.lsrk','digest.lsrk')]
    replay = work / 'replay.lsrk'
    replay.write_bytes(sp.check_output(['python3', '-B', 'oracle/replay.py', 'gate', work], cwd='compare'))
    return dict(compiler=os.environ['K_PIN'], exact3=os.environ['EXACT3_PIN'], command=command,
                files=hashes(p.resolve() for p in paths + [source]), staged=imports(replay))


def validate(result):
    with result.open() as stream:
        rows = list(csv.DictReader(stream, delimiter='\t', quoting=csv.QUOTE_NONE))
    assert len(rows) == 40
    with Path('compare/mutation-survivors.tsv').open() as stream:
        reasons = {(r['line'], r['was'], r['became']) for r in csv.DictReader(stream, delimiter='\t')
                   if r['file'] == source.name and r['reason'].strip()}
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
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as work:
        work = Path(work).resolve()
        current = inputs(work)
        if os.environ.get('DT_REFRESH_SWEEPS') == '1':
            result = work / table.name
            trial = sp.run([*command, '--out', result])
            count = validate(result)
            assert trial.returncode == int(bool(count)) and current == inputs(work)
            table.write_bytes(result.read_bytes())
            current['result'] = hashes([table.resolve()])
            manifest.write_text(json.dumps(current, indent=2) + '\n')
        else:
            current['result'] = hashes([table.resolve()])
            if json.loads(manifest.read_text()) != current:
                raise RuntimeError('Stale digest sample. Run DT_REFRESH_SWEEPS=1 python3 -B oracle/digest_sample.py')
            count = validate(table)
        print('digest sample:', 40-count, 'refused,', count, 'documented survivors', flush=True)


if __name__ == '__main__':
    check_sample()
