"""Rebuild mutation-results.tsv from the kmutate reports of oracle/campaign.sh.

kmutate picks its faults from the file text, the seed and --max alone, so
the exact offset of every reported edit is recomputed here from the same
sources. Each initial survivor is rebuilt against the current suite with
oracle/recheck.py; the final column records that result.

    python3 oracle/ledger.py CAMPAIGN_DIR [--seed 1] [--max 12]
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
    ap.add_argument('campaign')
    ap.add_argument('--seed', type=int, default=1)
    ap.add_argument('--max', type=int, default=12)
    a = ap.parse_args()
    km = kmutate()
    rows = []
    for report in sorted(Path(a.campaign).glob('*.tsv')):
        with open(report, encoding='utf-8') as f:
            seen = list(csv.DictReader(f, delimiter='\t', quoting=csv.QUOTE_NONE))
        if not seen:
            continue
        file = seen[0]['file']
        src = Path(file).read_text(encoding='utf-8')
        edits = []
        for cls, s, e, rep in picked(km, src, a.seed, a.max):
            line = src.count('\n', 0, s) + 1
            column = s - (src.rfind('\n', 0, s) + 1) + 1
            edits.append((line, column, s, src[s:e], rep))
        edits.sort(key=lambda x: x[0])
        assert len(edits) == len(seen), (file, len(edits), len(seen))
        for (line, column, start, old, new), row in zip(edits, seen):
            assert int(row['line']) == line and row['was'] == old.strip(), (file, row, line, old)
            assert row['became'] == (new.strip() or '(removed)'), (file, row, new)
            final = row['result']
            if final == 'SURVIVED':
                final = replay(file, start, old, new)
                final = 'SURVIVED' if final == 'SURVIVED' else 'refused'
            rows.append((file, line, column, json.dumps(old), json.dumps(new), row['result'], final))
            print(*rows[-1], sep='\t', flush=True)
    with open('mutation-results.tsv', 'w', encoding='utf-8') as out:
        out.write('file\tline\tcolumn\toriginal\treplacement\tinitial\tfinal\n')
        for r in rows:
            out.write('\t'.join(map(str, r)) + '\n')


if __name__ == '__main__':
    main()
