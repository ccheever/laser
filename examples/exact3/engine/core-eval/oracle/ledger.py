"""Rebuild mutation-results.tsv from the kmutate reports of oracle/campaign.sh.

kmutate picks its faults from the file text, the seed and --max alone, so
the exact offset of every reported edit is recomputed here from the same
sources. Each initial survivor is rebuilt against the current suite with
oracle/recheck.py; the final column records that result. Each row names
the compiler pin and the digest of the inputs it ran on (oracle/inputs.py).

    python3 oracle/ledger.py DIR:SEED [DIR:SEED ...] [--max 12] [--out mutation-results.tsv]

Each DIR holds the reports of one kmutate sample run with SEED.
"""
import argparse
import csv
import importlib.machinery
import importlib.util
import json
import os
from pathlib import Path
import random
import shutil
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).parent))
from recheck import replay
import inputs


def kmutate():
    path = shutil.which('kmutate')
    loader = importlib.machinery.SourceFileLoader('kmutate', path)
    spec = importlib.util.spec_from_loader('kmutate', loader)
    module = importlib.util.module_from_spec(spec)
    loader.exec_module(module)
    return module


def picked(km, src, seed, most):
    rng = random.Random(seed)
    every = km.faults(src)
    chosen = []
    for cls in (1, 2, 3):
        group = [f for f in every if f[0] == cls]
        rng.shuffle(group)
        chosen += group
    return chosen[:most]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('campaigns', nargs='+')
    ap.add_argument('--max', type=int, default=12)
    ap.add_argument('--out', default='mutation-results.tsv')
    a = ap.parse_args()
    km = kmutate()
    rows = []
    reports = []
    for spec in a.campaigns:
        directory, seed = spec.rsplit(':', 1)
        reports += [(int(seed), r) for r in sorted(Path(directory).glob('*.tsv'))]
    for seed, report in reports:
        with open(report, encoding='utf-8') as f:
            seen = list(csv.DictReader(f, delimiter='\t', quoting=csv.QUOTE_NONE))
        if not seen:
            continue
        file = seen[0]['file']
        src = Path(file).read_text(encoding='utf-8')
        edits = []
        for cls, s, e, rep in picked(km, src, seed, a.max):
            line = src.count('\n', 0, s) + 1
            column = s - (src.rfind('\n', 0, s) + 1) + 1
            edits.append((line, column, s, src[s:e], rep))
        edits.sort(key=lambda x: x[0])
        assert len(edits) == len(seen), (file, len(edits), len(seen))
        for (line, column, start, old, new), row in zip(edits, seen):
            assert int(row['line']) == line and row['was'] == old.strip(), (file, row, line, old)
            assert row['became'] == (new.strip() or '(removed)'), (file, row, new)
            rows.append([seed, file, line, column, start, old, new, row['result']])
    from concurrent.futures import ThreadPoolExecutor
    def final(r):
        if r[7] != 'SURVIVED':
            return r[7]
        return 'SURVIVED' if replay(r[1], r[4], r[5], r[6]) == 'SURVIVED' else 'refused'
    with ThreadPoolExecutor(int(os.environ.get('KMUTATE_JOBS', '1'))) as workers:
        finals = list(workers.map(final, rows))
    pin = os.environ['K_PIN'][:8]
    names, read = inputs.tree()
    digests = {}
    rows = [(seed, pin, digests.setdefault(file, inputs.digest(read, names, file, pin)),
             file, line, column, json.dumps(old), json.dumps(new), initial, f)
            for (seed, file, line, column, _, old, new, initial), f in zip(rows, finals)]
    for r in rows:
        print(*r, sep='\t')
    with open(a.out, 'w', encoding='utf-8') as out:
        out.write('seed\tpin\tinputs\tfile\tline\tcolumn\toriginal\treplacement\tinitial\tfinal\n')
        for r in rows:
            out.write('\t'.join(map(str, r)) + '\n')


if __name__ == '__main__':
    main()
