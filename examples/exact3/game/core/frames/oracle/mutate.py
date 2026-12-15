"""Re-run the selected kmutate changes on the full committed-vector replay."""
import csv
import sys
import os
from pathlib import Path
import re
import subprocess as sp

home = Path(__file__).resolve().parents[1]
src = Path('tests.lsrk').read_text()
name={(): 'faults.tsv', ('extra',): 'extra.tsv', ('warm',): 'warm.tsv'}[tuple(sys.argv[1:])]
cases = list(csv.DictReader((home/'oracle'/name).open(),delimiter='\t'))
for i,case in enumerate(cases):
    file = case['file']
    orig = (home/file).read_text()
    assert src.count(orig)==1
    lines = orig.splitlines(keepends=True)
    index=int(case['line'])-1
    was,now=case['was'],case['became'].replace('(removed)','')
    assert was in lines[index],case
    lines[index]=lines[index].replace(was,now,1)
    path=Path(f'mutant{i}.lsrk')
    path.write_text(src.replace(orig,''.join(lines)))
    check=sp.run([os.environ['LASER'],'test',path],stdout=sp.PIPE,stderr=sp.STDOUT,text=True,timeout=300)
    log=check.stdout
    path.with_suffix('.log').write_text(log)
    if not check.returncode or 'FAIL test_gc_frames_' not in log:
        print(log[-1200:])
        raise RuntimeError(case)
    print(f"refused {file} {index+1} {was} -> {now}",flush=True)
