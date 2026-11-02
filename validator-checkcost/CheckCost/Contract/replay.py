#!/usr/bin/env python3
"""[observed] Paired, serial comparisons with one identical imported environment."""
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
RAW = ROOT/'raw/ck1z'
selections = {'original': 'module ZContract\n', 'replacement': 'prefix CheckCost.Contract\n'}
selections['paired'] = selections['original']+selections['replacement']
for name, content in selections.items(): (RAW/(name+'.selection')).write_text(content)


def run(tag, mode, target='CheckCost.Contract.Audit', gb=32):
    command = ['python3', str(HERE/'measure.py'), tag, 'validator-checkcost', '--gb', str(gb), '--',
               'lake', 'env', 'lean', '--run', '../showcase/checking/ReplayProfile.lean',
               target, mode, '../raw/ck1z/'+tag+'.tsv']
    result = subprocess.run(command, cwd=ROOT, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    (RAW/(tag+'.console.txt')).write_text(result.stdout)
    print(tag, result.returncode, flush=True)
    if result.returncode: raise SystemExit(result.returncode)


if __name__ == '__main__':
    args = sys.argv[1:]
    if args == ['--deps']:
        run('deps', 'deps')
    elif args == ['--paired']:
        for i in range(1,4): run(f'paired-{i}', 'select:../raw/ck1z/paired.selection', gb=90)
    elif args == ['--replacement']:
        run('replacement-probe', 'select:../raw/ck1z/replacement.selection')
    elif not args:
        for i in range(1,4):
            for variant in ['original','replacement']:
                run(f'{variant}-{i}', f'select:../raw/ck1z/{variant}.selection', gb=90 if variant=='original' else 32)
    else:
        raise SystemExit('expected no arguments, --replacement, --paired, or --deps')
