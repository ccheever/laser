"""Independent source mutations against the same committed replay."""
import csv
import json
import os
from pathlib import Path
import subprocess
import sys
from collections import Counter

out=Path(os.environ['CARGO_TARGET_DIR'])/'forma-edit-audit'
out.mkdir(exist_ok=True)
cmd='if [ -n "${LANE_ROOT:-}" ] && [ -f "$LANE_ROOT/lane-env.sh" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 edit/oracle/check_edit.py mutate'
files=Path('edit/JOIN.txt').read_text().splitlines()
selected=sys.argv[1:] or files
for file in selected:
    if file=='collect': continue
    assert file in files
    path=Path('edit')/file
    target=out/(file+'.tsv')
    r=subprocess.run(['kmutate',path,'--root','.','--run',cmd,'--max','8','--seed','1','--jobs','1','--timeout','90','--out',target])
    assert r.returncode in (0,1) and target.exists()
rows=[]
counts={}
for file in files:
    target=out/(file+'.tsv')
    if not target.exists(): continue
    with target.open() as f: cases=list(csv.DictReader(f,delimiter='\t'))
    assert len(cases)==8
    lines=(Path('edit')/file).read_text().splitlines()
    for case in cases:
        del case['seconds']
        assert lines[int(case['line'])-1].strip()==case['source'].strip(),case
        assert case['result'] in ('refused','SURVIVED'),case
    counts[file]=Counter(r['result'] for r in cases)
    rows.extend(cases)
print(counts)
if len(counts)==len(files):
    with open('edit/oracle/mutation-audit.tsv','w') as f:
        writer=csv.DictWriter(f,fieldnames=rows[0],delimiter='\t',lineterminator='\n')
        writer.writeheader()
        writer.writerows(rows)
    Path('edit/oracle/mutation-audit.json').write_text(json.dumps(counts,indent=2)+'\n')
    def key(row):
        return tuple(row[k] for k in ('file','line','was','became'))
    survived=Counter(key(r) for r in rows if r['result']=='SURVIVED')
    with open('edit/mutation-survivors.tsv') as f:
        reasons=Counter(key(r) for r in csv.DictReader(f,delimiter='\t') if r['reason'].strip())
    assert survived==reasons,(survived-reasons,reasons-survived)
