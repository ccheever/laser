"""Re-run the per-file kmutate sample and require an explanation for every survivor."""
import csv, subprocess, sys
from stock import P,base

def read(path):
    with path.open() as stream:
        return list(csv.DictReader(stream,delimiter='\t'))

def key(row):
    return tuple(row[k] for k in ('file','line','was','became'))

files=[path for path in P('order').read_text().splitlines() if not path.startswith('vendor/')]
excused={key(row) for row in read(P('mutation-survivors.tsv')) if row['reason']}
totals=[]
for name in files:
    log=base/f'{name}.tsv'
    status=0
    if '--summarize' not in sys.argv:
        log.unlink(missing_ok=True)
        status=subprocess.call(['./audit.sh',name])
    rows=read(log)
    assert len(rows)==40,name
    survived=[r for r in rows if r['result']=='SURVIVED']
    assert all(r['result'] in ('SURVIVED','refused') for r in rows),name
    assert not status or survived,name
    for r in survived:
        assert key(r) in excused,r
        excused.remove(key(r))
    totals.append([name,len(rows),len(rows)-len(survived),len(survived)])
assert not excused,excused
with P('oracle/mutations.tsv').open('w') as stream:
    writer=csv.writer(stream,delimiter='\t',lineterminator='\n')
    writer.writerow(['file','sampled','refused','equivalent'])
    writer.writerows(totals)
