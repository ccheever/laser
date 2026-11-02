#!/usr/bin/env python3
"""[observed] Independent guarded processes keep each part's RSS attributable."""
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
RAW = ROOT / 'raw/ck1z'

def run(tag, module, declarations):
    selection = RAW / (tag + '.selection')
    selection.write_text(''.join('decl ' + n + suffix + '\n'
                                for n in declarations for suffix in ['', '._proof_1_1']))
    command = ['python3', str(HERE/'measure.py'), tag, 'validator-checkcost', '--gb', '90', '--',
               'lake', 'env', 'lean', '--run', '../showcase/checking/ReplayProfile.lean', module,
               'select:../raw/ck1z/' + selection.name, '../raw/ck1z/' + tag + '.tsv']
    result = subprocess.run(command, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    (RAW/(tag+'.console.txt')).write_text(result.stdout)
    print(tag, result.returncode, flush=True)
    if result.returncode: raise SystemExit(result.returncode)

if __name__ == '__main__':
    if sys.argv[1:]:
        names = sys.argv[1:]
    else:
        names = [f'{part}{i:02d}' for i in [16, 17] + list(range(16))
                 for part in ['framePart', 'stmtPart', 'dagPart']]
        names += ['distinct_functions', 'distinct_layouts', 'distinct_constants', 'layouts', 'header']
        names += [f'conjunct{i:02d}' for i in range(11)]
    for name in names:
        family = ('Conjuncts' if name.startswith('conjunct') else
                  'FrameDiagnosis' if name.startswith(('localsDistinct', 'localKinds', 'bindingPairs')) else 'Diagnose')
        module = 'CheckCost.Contract.' + family
        run('diag-'+name, module, ['CheckCost.Contract.Diagnose.'+name])
