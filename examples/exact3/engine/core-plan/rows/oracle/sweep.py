"""Reproduce the supplemental kmutate sample and account for every survivor."""
from pathlib import Path
import collections,csv,os,subprocess,sys
dest=Path(os.environ['CARGO_TARGET_DIR'])/'cp_rows/sweep'
dest.mkdir(exist_ok=True,parents=True)
fields=['file','line','was','became','result']
counts=collections.Counter()
with open('mutation-survivors.tsv') as stream:
    equivalent={tuple(row[k] for k in fields[:-1]) for row in csv.DictReader(stream,delimiter='\t')}
rows=[]
for path in sorted(Path('.').glob('*.lsrk')):
    name=path.stem
    n=40 if name in ['index','readers','roots'] else 12
    log=dest/(name+'.tsv')
    if sys.argv[1:]!=['collect']:
        log.unlink(missing_ok=True)
        cmd='if test -n "${LANE_ROOT:-}"; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutant.py '+name
        result=subprocess.run(['kmutate',path,'--max',str(n),'--root','.','--run',cmd,'--out',log])
        assert result.returncode in (0,1)
    with log.open() as stream:
        sample=list(csv.DictReader(stream,delimiter='\t'))
    assert len(sample)==(37 if name=='roots' else n),name
    for row in sample:
        counts[row['result']]+=1
        assert row['file']==str(path)
        key=tuple(row[k] for k in fields[:-1])
        if row['result']=='SURVIVED':equivalent.remove(key)
        else:assert row['result']=='refused'
        rows.append([*key,row['result']])
assert not equivalent
with open('oracle/sweep.tsv','w') as stream:
    w=csv.writer(stream,delimiter='\t',lineterminator='\n')
    w.writerow(fields)
    w.writerows(rows)
print(len(rows),dict(counts))
