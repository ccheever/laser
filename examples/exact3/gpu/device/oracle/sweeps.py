"""The kmutate sweep ledger, mutation-sweeps.tsv (WORKAROUNDS, "Mutation
sweeps cost half of the fleet's CPU", item 3; "What 31 reviews found most
often", item 6).

A recorded sweep stands for its file while everything its command read is
unchanged: the swept file, the K it joins, the tests, vectors and scripts
the command runs, and the compiler pin. Each row keeps a hash of the swept
file and one of those inputs, with the pin.

  python3 oracle/sweeps.py                 verify every row (check.sh)
  python3 oracle/sweeps.py record FILE SEED KMUTATE_TSV FAST RUN
                                           add or replace FILE's row

FILE is relative to this directory (view.lsrk, shared/handle.lsrk).
Verification fails when a row's hashes or pin differ from the tree:
sweep that file again rather than replay its count."""
import hashlib, os, subprocess, sys
from pathlib import Path

here = Path(__file__).resolve().parent.parent
ledger = here / 'mutation-sweeps.tsv'
head = ['file', 'seed', 'faults', 'refused', 'timed_out', 'survived', 'pin', 'file_sha256', 'inputs_sha256', 'fast', 'run']


def inputs(file):
    """Every file the sweep command for FILE reads, relative to here."""
    if file.startswith('shared/'):
        # shared/check.py trial: the three published files, their tests,
        # the consumer generator and probe.rs (with the stock crate).
        paths = [p for p in (here / 'shared').rglob('*') if p.is_file() and
                 (p.suffix == '.lsrk' or p.name in ('check.py', 'probe.rs'))]
    else:
        # oracle/trial.py: the joined K, the direct tests and every
        # committed vector, session and schema, through oracle/check.c.
        order = (here / 'sources.order').read_text().split()
        paths = [p for pattern in order for p in here.glob(pattern)]
        paths += [here / 'sources.order', here / 'oracle/trial.py', here / 'oracle/check.c', here / 'oracle/pack.py']
        paths += [p for p in (here / 'oracle/committed').rglob('*') if p.is_file()]
    paths = sorted({p.relative_to(here).as_posix() for p in paths})
    h = hashlib.sha256()
    for rel in paths:
        h.update(rel.encode() + b'\0' + hashlib.sha256((here / rel).read_bytes()).digest())
    return h.hexdigest(), len(paths)


def sha(file):
    return hashlib.sha256((here / file).read_bytes()).hexdigest()


def pin():
    laser = os.path.realpath(subprocess.run(['sh', '-c', 'command -v "$LASER"'], capture_output=True, text=True).stdout.strip() or os.environ['LASER'])
    r = subprocess.run(['git', '-C', os.path.dirname(laser), 'rev-parse', 'HEAD'], capture_output=True, text=True)
    return r.stdout.strip() if r.returncode == 0 else os.environ['K_PIN']


def rows():
    if not ledger.exists():
        return []
    lines = ledger.read_text().splitlines()
    assert lines[0].split('\t') == head, 'mutation-sweeps.tsv header'
    return [dict(zip(head, l.split('\t'))) for l in lines[1:] if l]


def main():
    if sys.argv[1:2] == ['record']:
        file, seed, tsv, fast, run = sys.argv[2:7]
        results = [l.split('\t')[5] for l in Path(tsv).read_text().splitlines()[1:] if l]
        row = dict(file=file, seed=seed, faults=len(results), refused=results.count('refused'),
                   timed_out=results.count('timeout'), survived=results.count('SURVIVED'), pin=pin(),
                   file_sha256=sha(file), inputs_sha256=inputs(file)[0], fast=fast, run=run)
        kept = [r for r in rows() if r['file'] != file] + [row]
        ledger.write_text('\t'.join(head) + '\n' + ''.join('\t'.join(str(r[k]) for k in head) + '\n' for r in sorted(kept, key=lambda r: r['file'])))
        print('\t'.join(str(row[k]) for k in head))
        return
    current, stale = pin(), []
    for r in rows():
        why = [w for w, bad in (('file', sha(r['file']) != r['file_sha256']), ('inputs', inputs(r['file'])[0] != r['inputs_sha256']),
                                ('compiler pin', r['pin'] != current)) if bad]
        if why:
            stale.append(f"{r['file']} ({', '.join(why)} changed)")
        else:
            print(f"sweep current: {r['file']} seed {r['seed']}: {r['faults']} faults, {r['refused']} refused, "
                  f"{r['timed_out']} timed out, {r['survived']} survived, under {r['pin'][:8]}")
    if stale:
        sys.exit('sweep again; the recorded result no longer stands for: ' + '; '.join(stale))
    print(f'{len(rows())} recorded sweeps current')


if __name__ == '__main__':
    main()
