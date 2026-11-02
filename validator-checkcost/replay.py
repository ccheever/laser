#!/usr/bin/env python3
"""[observed] Serial, interleaved original/Array/tree selection-mode replays."""
import json
from pathlib import Path
import subprocess
import sys

PKG = Path(__file__).resolve().parent
ROOT = PKG.parent
RAW = ROOT / 'raw/ck1a'
records = json.loads((PKG / 'facts.json').read_text())
originals = sorted({r['original'] for r in records})
(RAW / 'original.selection').write_text(''.join('decl ' + n + '\n' for n in originals))
for variant, tag in [('ArrayFacts', 'array'), ('TreeFacts', 'tree')]:
    modules = {'CheckCost.Lz4.Table'}
    if tag == 'tree':
        modules.add('CheckCost.Lz4.Tree')
    for r in records:
        if r['variant'] == variant or r['family'] in ['Image', 'Static', 'Footprint', 'ABI']:
            modules.add('CheckCost.Lz4.' + r['variant'] + r['family'])
    (RAW / (tag + '.selection')).write_text(''.join('module ' + m + '\n' for m in sorted(modules)))

order = [(1, 'original'), (1, 'array'), (1, 'tree'),
         (2, 'original'), (2, 'tree'), (2, 'array'),
         (3, 'original'), (3, 'array'), (3, 'tree')]
if sys.argv[1:] == ['--paired']:
    (RAW / 'paired.selection').write_text((RAW / 'original.selection').read_text() +
                                         (RAW / 'array.selection').read_text() +
                                         (RAW / 'tree.selection').read_text())
    order = [(i, 'paired') for i in [1, 2, 3]]
if sys.argv[1:] == ['--deps']:
    order = [(0, 'deps')]
for rep, variant in order:
    tag = f'{variant}-{rep}' if rep else variant
    mode = 'deps' if variant == 'deps' else f'select:../raw/ck1a/{variant}.selection'
    command = ['python3', str(PKG / 'measure.py'), tag, 'validator-checkcost', '--gb', '32', '--',
               'lake', 'env', 'lean', '--run', '../showcase/checking/ReplayProfile.lean',
               'CheckCost', mode, f'../raw/ck1a/{tag}.tsv']
    print(tag, flush=True)
    result = subprocess.run(command, cwd=ROOT)
    if result.returncode:
        sys.exit(result.returncode)
