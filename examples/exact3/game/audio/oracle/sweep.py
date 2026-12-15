"""Run the independent fault sweep or audit its raw kmutate tables."""
import argparse
import csv
import os
import subprocess
import sys
from collections import Counter
from pathlib import Path


def key(row):
    return tuple(row[name] for name in ('file', 'line', 'was', 'became'))


def read(path):
    with path.open() as src:
        return list(csv.DictReader(src, delimiter='\t'))


def run(path, table, jobs):
    table.parent.mkdir(parents=True, exist_ok=True)
    env = dict(os.environ)
    env.pop('AUDIO_WASM', None)
    secs = 15 if env.get('AUDIO_PILOT') else 600
    if path.name == 'digest.lsrk':
        env['AUDIO_WASM'] = '1'
        secs = 100
        jobs = 1
    cmd = 'bash oracle/seed.sh'
    if env.get('BASH_ENV'):
        cmd = '. "$BASH_ENV" && ' + cmd
    proc = subprocess.run(['kmutate', path, '--root', '.', '--jobs', str(jobs),
                           '--timeout', str(secs), '--run', cmd, '--out', table],
                          env=env, stdout=sys.stderr)
    if proc.returncode not in (0, 1):
        proc.check_returncode()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('directory', type=Path, help='raw tables outside this crate')
    parser.add_argument('--summarize', action='store_true', help='read existing tables')
    parser.add_argument('--jobs', type=int, default=1)
    args = parser.parse_args()
    out = args.directory.resolve()
    os.chdir(Path(__file__).resolve().parents[1])
    if not args.summarize:
        out.mkdir(parents=True, exist_ok=False)
    counts = Counter()
    survivors = Counter()
    writer = csv.writer(sys.stdout, delimiter='\t', lineterminator='\n')
    writer.writerow(['file', 'seeded', 'refused', 'timeout', 'survived'])
    paths = sorted(Path('.').glob('*.lsrk')) + [Path('oracle', n+'.lsrk')
                                               for n in ('digest', 'fixtures', 'replay')]
    for path in paths:
        table = (out/path).with_suffix('.tsv')
        if not args.summarize:
            run(path, table, args.jobs)
        rows = read(table)
        for row in rows:
            assert row['file'] == str(path)
            assert row['result'] in ('SURVIVED', 'timeout', 'refused')
            if row['result'] == 'SURVIVED':
                survivors[key(row)] += 1
            if row['result'] == 'timeout':
                print('timeout', *key(row), file=sys.stderr)
        totals = Counter(r['result'] for r in rows)
        counts.update(totals)
        writer.writerow([path, len(rows), totals['refused'], totals['timeout'], totals['SURVIVED']])
    print('Seeded', sum(counts.values()), dict(counts), file=sys.stderr)
    expected = Counter(key(r) for r in read(Path('mutation-survivors.tsv'))
                       if r['origin']=='kmutate')
    if expected != survivors:
        print('New', survivors-expected, 'Missing', expected-survivors, file=sys.stderr)
        raise SystemExit(1)


if __name__ == '__main__':
    main()
