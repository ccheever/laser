"""Repeat selected surviving kmutate rows with the current vectors."""
import csv
import os
from pathlib import Path
import random
import runpy
import shutil
import subprocess
import sys
import tempfile

import join

root=Path.cwd()
target=Path(os.environ['CARGO_TARGET_DIR'])
faults=runpy.run_path(shutil.which('kmutate'))['faults']


def replay(staged,tag):
    result=subprocess.run(['bash','oracle/replay.sh'],cwd=staged,stdout=subprocess.PIPE,
                          stderr=subprocess.STDOUT,text=True,timeout=600)
    (target/(tag+'.log')).write_text(result.stdout)
    return result.returncode


def retry(source,rows,staged):
    src=(root/source).read_text()
    rng=random.Random(1)
    selected=[]
    for group in range(1,4):
        changes=[f for f in faults(src) if f[0]==group]
        rng.shuffle(changes)
        selected+=changes
    selected=sorted(selected[:40],key=lambda f:src.count('\n',0,f[1]))
    assert len(rows)==len(selected)
    out=target/(source+'.rerun.tsv')
    with out.open('w') as dst:
        writer=csv.writer(dst,delimiter='\t',lineterminator='\n')
        writer.writerow(['file','line','class','was','became','result','seconds','source','initial'])
        for i,((group,start,end,text),row) in enumerate(zip(selected,rows)):
            assert row[:5]==[source,str(1+src.count('\n',0,start)),str(group),src[start:end].strip(),text.strip() or '(removed)']
            initial=row[5]
            if initial=='SURVIVED':
                (staged/source).write_text(src[:start]+text+src[end:])
                code=replay(staged,source+'-'+str(i))
                row[5]='refused' if code else 'SURVIVED'
                print(source,i,row[1],row[5],flush=True)
                (staged/source).write_text(src)
            writer.writerow(row+[initial])
            dst.flush()


with tempfile.TemporaryDirectory(dir=target) as td:
    staged=Path(td)
    os.environ['TMPDIR']=td
    (staged/'oracle').mkdir()
    for f in [*root.glob('*.lsrk'),root/'order',root/'../paths/root.lsrk',root/'../shared.lsrk',*(root/'vendor/base').glob('*.lsrk')]:
        shutil.copy(f,staged/f.name)
    for f in [*(root/'oracle').glob('*.lsrk'),*(root/'oracle'/name for name in ('join.py','replay.sh','wasm.js','wasm.py'))]:
        shutil.copy(f,staged/'oracle'/f.name)
    join.stage(root,staged)
    assert replay(staged,'retry-original')==0
    for path in sys.argv[1:]:
        with open(path) as f:
            rows=list(csv.reader(f,delimiter='\t'))[1:]
        retry(rows[0][0],rows,staged)
