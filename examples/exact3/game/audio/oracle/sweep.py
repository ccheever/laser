"""Sweep K files with kmutate and record each result with the hashes it holds under.

A recorded result holds while the swept file, the K it joins, the vectors and
scripts the sweep command reads and the compiler pin are unchanged. check.py
calls verify() in place of sweeping again.

    python3 oracle/sweep.py DIR [FILE ...]   sweep FILEs (default: all) into DIR
                                              and update oracle/sweep.tsv
    python3 oracle/sweep.py --verify          check oracle/sweep.tsv in place
"""
import argparse
import csv
import hashlib
import os
import shutil
import subprocess
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
RECORD = Path('oracle/sweep.tsv')
NOTES = Path('mutation-survivors.tsv')
FIELDS = ['file', 'seeded', 'refused', 'timeout', 'survived', 'pin', 'sha256', 'inputs', 'table', 'table_sha256']
# What `bash oracle/seed.sh` reads besides the swept file, and the Pilot driver.
HARNESS = ['oracle/seed.sh', 'oracle/prepare.sh', 'oracle/toolchain.sh', 'oracle/runpilot.rs', 'oracle/clang',
           'oracle/wasm.mjs', 'oracle/digests.txt', 'modules'] + [
    f'oracle/{n}.lsrk' for n in ('replay', 'fixtures', 'digest', 'audit', 'reference', 'storage', 'reasons',
                                 'limits', 'scenes', 'challenges', 'schedules', 'windows', 'banks')]


def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def read(path):
    with Path(path).open() as src:
        return list(csv.DictReader(src, delimiter='\t'))


def key(row):
    return tuple(row[name] for name in ('file', 'line', 'was', 'became'))


def swept():
    return sorted(str(p) for p in Path('.').glob('*.lsrk')) + [f'oracle/{n}.lsrk' for n in ('digest', 'fixtures', 'replay')]


def inputs(name):
    """One hash over the harness, every joined K file but `name`, and vendored K."""
    joined = set(HARNESS) | set(swept()) | {str(p) for p in Path('vendor').rglob('*.lsrk')}
    joined.discard(name)
    lines = ''.join(f'{p} {sha(p)}\n' for p in sorted(joined))
    return hashlib.sha256(lines.encode()).hexdigest()


def pin():
    return os.environ['K_PIN'][:8]


def run(name, table, jobs):
    env = dict(os.environ)
    env.pop('AUDIO_WASM', None)
    # Pilot is only the fast stage; the whole command runs the three arms.
    pilot = env.pop('AUDIO_PILOT', '')
    cmd = ['kmutate', name, '--root', '.', '--max', '40', '--jobs', str(jobs), '--timeout', '900',
           '--run', 'bash oracle/seed.sh', '--out', str(table)]
    if name == 'oracle/digest.lsrk':
        env['AUDIO_WASM'] = '1'
        cmd[cmd.index('--jobs') + 1] = '1'
    elif pilot:
        cmd += ['--fast', f'AUDIO_PILOT={pilot} bash oracle/seed.sh']
    proc = subprocess.run(cmd, env=env, stdout=sys.stderr)
    if proc.returncode not in (0, 1):
        proc.check_returncode()


def record(name, table):
    rows = read(table)
    totals = Counter(r['result'] for r in rows)
    keep = Path('oracle/sweeps')/(name.replace('/', '_')[:-5] + '.tsv')
    keep.parent.mkdir(exist_ok=True)
    shutil.copy(table, keep)
    return dict(file=name, seeded=len(rows), refused=totals['refused'], timeout=totals['timeout'],
                survived=totals['SURVIVED'], pin=pin(), sha256=sha(name), inputs=inputs(name),
                table=str(keep), table_sha256=sha(keep))


def verify():
    rows = read(RECORD)
    assert [r['file'] for r in rows] == swept(), 'oracle/sweep.tsv must list every swept file in order'
    noted = Counter(key(r) for r in read(NOTES))
    found = Counter()
    for r in rows:
        name = r['file']
        assert r['pin'] == pin(), (name, 'swept under', r['pin'])
        assert sha(name) == r['sha256'], (name, 'changed since its sweep')
        assert inputs(name) == r['inputs'], (name, 'vectors, scripts or joined K changed since its sweep')
        assert sha(r['table']) == r['table_sha256'], (name, 'raw table changed')
        table = read(r['table'])
        assert len(table) <= 40, name  # types and fixtures hold no mutable site
        assert all(t['file'] == name and t['result'] in ('refused', 'SURVIVED', 'timeout') for t in table)
        totals = Counter(t['result'] for t in table)
        assert [int(r[k]) for k in ('seeded', 'refused', 'timeout', 'survived')] == \
            [len(table), totals['refused'], totals['timeout'], totals['SURVIVED']], name
        found.update(key(t) for t in table if t['result'] == 'SURVIVED')
    missing = [k for k in found if k not in noted]
    assert not missing, ('survivors without a vector or an equivalence', missing)
    return dict(file=str(RECORD), sha256=sha(RECORD), files=len(rows), pin=pin(),
                seeded=sum(int(r['seeded']) for r in rows), refused=sum(int(r['refused']) for r in rows),
                timeout=sum(int(r['timeout']) for r in rows), survived=sum(int(r['survived']) for r in rows))


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('directory', type=Path, nargs='?', help='raw tables outside this crate')
    parser.add_argument('files', nargs='*')
    parser.add_argument('--jobs', type=int, default=2)
    parser.add_argument('--verify', action='store_true')
    args = parser.parse_args()
    os.chdir(ROOT)
    if args.verify:
        print(verify())
        return
    assert args.jobs <= 2
    out = args.directory.resolve()
    out.mkdir(parents=True, exist_ok=True)
    names = args.files or swept()
    rows = {r['file']: r for r in read(RECORD)} if RECORD.exists() else {}
    for name in names:
        before = (sha(name), inputs(name))
        table = out/(name.replace('/', '_')[:-5] + '.tsv')
        run(name, table, args.jobs)
        assert before == (sha(name), inputs(name)), (name, 'inputs changed during its sweep')
        rows[name] = record(name, table)
        with RECORD.open('w') as fp:
            writer = csv.DictWriter(fp, FIELDS, delimiter='\t', lineterminator='\n')
            writer.writeheader()
            writer.writerows(rows[n] for n in swept() if n in rows)
        print(name, rows[name]['refused'], 'of', rows[name]['seeded'], 'refused', file=sys.stderr)


if __name__ == '__main__':
    main()
