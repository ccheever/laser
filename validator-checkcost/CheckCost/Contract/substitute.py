#!/usr/bin/env python3
"""[observed] Check every remaining declaration and the replacement; skip only old ZContract."""
from pathlib import Path
import os
import subprocess
import sys

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[2]
RAW=ROOT/'raw/ck1z'


def measure(tag,target,mode,deadline):
    command=['python3',str(HERE/'measure.py'),tag,'validator-checkcost','--gb','90','--',
             'lake','env','lean','--run','../showcase/checking/ReplayProfile.lean',
             target,mode,'../raw/ck1z/'+tag+'.tsv']
    result=subprocess.run(command,cwd=ROOT,env={**os.environ,'CC0_DEADLINE_UTC':deadline},
                          text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (RAW/(tag+'.console.txt')).write_text(result.stdout)
    print(tag,result.returncode,flush=True)
    return result.returncode


if __name__=='__main__':
    label=sys.argv[1]
    assert label in ['s3','lz4']
    target='Validator.S3.Axioms' if label=='s3' else 'Lz4W.Headline'
    deadline=os.environ.get('CC0_DEADLINE_UTC',
        '2026-11-02T20:27:00+00:00' if label=='s3' else '2026-11-02T20:34:00+00:00')
    imports=RAW/(label+'-imports.txt')
    imports.write_text(target+'\nCheckCost.Contract.Final\n')
    target_arg='@../raw/ck1z/'+imports.name
    tag=label+'-closure'
    rc=measure(tag,target_arg,'deps',deadline)
    if rc: raise SystemExit(rc)
    modules=[line.split('\t')[0] for line in (RAW/(tag+'.tsv.modules.tsv')).read_text().splitlines()]
    assert 'ZContract' in modules
    assert 'CheckCost.Contract.Final' in modules
    selection=RAW/(label+'-substitution.selection')
    selection.write_text(''.join('module '+name+'\n' for name in modules if name!='ZContract'))
    raise SystemExit(measure(label+'-substitution',target_arg,'select:../raw/ck1z/'+selection.name,deadline))
