#!/usr/bin/env python3
"""[observed] Interleaved exact stored terms, with identical imported closure."""
from run import run

for iteration in range(1,4):
    for block in ['0043','0906']:
        for label,prefix in [('old','Layout.Dscan.SliceG'),('new','Diag1k.FinalReps')]:
            for suffix,kind in [('._proof_1','decision'),('','wrapper')]:
                run(f'pair{iteration}-{block}-{label}-{kind}', [
                    'lake','env','lean','--run','Diag1k/Measure.lean',
                    'Diag1k.FinalReps','copy',prefix+'.block_'+block+suffix])
