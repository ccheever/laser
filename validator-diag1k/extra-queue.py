#!/usr/bin/env python3
"""[observed] Supplemental probes and checked shared-inventory candidate."""
import re
from pathlib import Path
from run import run

for module in ['Extra', 'FrozenProbes']:
    source = Path('Diag1k', module+'.lean').read_text()
    for name in re.findall(r'^def (\w+) : Prop', source, re.M):
        run('extra-'+name, ['lake', 'env', 'lean', '--run', 'Diag1k/Measure.lean',
                           'Diag1k.'+module, 'prop', 'Diag1k.'+module+'.'+name])
for name in ['forms_eq', 'decodeFrozen_eq']:
    run('bridge-'+name, ['lake', 'env', 'lean', '--run', 'Diag1k/Measure.lean',
                        'Diag1k.FrozenForms', 'copy', 'Diag1k.FrozenForms.'+name])
