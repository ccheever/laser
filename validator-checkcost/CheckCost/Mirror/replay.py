#!/usr/bin/env python3
"""[observed] One guarded Lean process at a time; three separate and paired repetitions."""
import json
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
RAW = ROOT / 'raw/ck1m'
RAW.mkdir(parents=True, exist_ok=True)
records = json.loads((HERE / 'facts.json').read_text())
# Select entire original modules so the snapshot_rfl auxiliaries are charged.
original = ''.join(f'module Validator.Lower.FragmentV1.CertificateLexerParts.F{i:02d}\n' for i in range(18))
replacement = 'prefix CheckCost.Mirror\n'
for tag, content in [('original', original), ('replacement', replacement),
                     ('paired', original+replacement)]:
    (RAW / (tag+'.selection')).write_text(content)
order = [(i, variant) for i in [1, 2, 3] for variant in ['original', 'replacement']]
if sys.argv[1:] == ['--paired']:
    order = [(i, 'paired') for i in [1, 2, 3]]
elif sys.argv[1:] == ['--deps']:
    order = [(0, 'deps')]
elif sys.argv[1:]:
    raise SystemExit('expected no arguments, --paired, or --deps')
for rep, variant in order:
    tag = f'{variant}-{rep}' if rep else variant
    mode = 'deps' if variant == 'deps' else f'select:../raw/ck1m/{variant}.selection'
    cmd = ['python3', str(HERE / 'measure.py'), tag, 'validator-checkcost', '--gb', '32', '--',
           'lake', 'env', 'lean', '--run', '../showcase/checking/ReplayProfile.lean',
           'CheckCost.Mirror.Audit', mode, f'../raw/ck1m/{tag}.tsv']
    print(tag, flush=True)
    result = subprocess.run(cmd, cwd=ROOT)
    if result.returncode:
        raise SystemExit(result.returncode)
