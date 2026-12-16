"""Measure the two ownership changes in isolation against optimized Rust."""
from pathlib import Path
import csv
import os
import json
import random
import statistics
import subprocess
import sys

def section(name,work):
    game=Path(os.environ['RUST_TREE'])/'game'
    harness=Path(__file__).parent/(name+'.rs')
    command=['rustc','--edition=2021','-O','-C','codegen-units=1','-C','overflow-checks=yes',
             harness.resolve(),'-Lnative='+str(work),'-lstatic=joined','-o',work/name]
    if name=='slot_section':
        build=subprocess.check_output(['cargo','build','--offline','--locked','--release',
            '--message-format=json','-p','exact-game-render-core'],cwd=game,text=True)
        files=[f for row in build.splitlines() if row.startswith('{')
               for f in json.loads(row).get('filenames',[])]
        rlib=next(f for f in files if 'libexact_game_core-' in f and f.endswith('.rlib'))
        command+=['--extern','exact_game_core='+rlib]
        command+=['-Ldependency='+p for p in sorted({str(Path(f).parent) for f in files})]
    subprocess.run(command,env=dict(os.environ,OUT_DIR=str(work)),cwd=game,check=True)
    output=subprocess.check_output([work/name],cwd=work,text=True)
    (work/(name+'.csv')).write_text(output)
    rows=list(csv.DictReader(output.splitlines()))
    assert len(rows)==21 and len(set(r['digest'] for r in rows))==1
    for ref in ('stock_ns','equivalent_ns'):
        rng=random.Random(412)
        ratios=[100*(int(r['k_ns'])/int(r[ref])-1) for r in rows]
        medians=sorted(statistics.median(rng.choices(ratios,k=len(rows))) for _ in range(10000))
        print(name,ref,statistics.median(ratios),medians[250],medians[9750])

if __name__=='__main__':
    work=Path(sys.argv[1]).resolve()
    for name in sys.argv[2:]:
        section(name,work)
