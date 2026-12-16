"""Re-run the per-file kmutate sample and require an explanation for every survivor."""
import csv, subprocess, sys, hashlib, os
from stock import P,base

def read(path):
    with path.open() as stream:
        return list(csv.DictReader(stream,delimiter='\t'))

def key(row):
    return tuple(row[k] for k in ('file','line','was','became'))

files=[path for path in P('order').read_text().splitlines() if not path.startswith('vendor/')]
# The same joined unit and vector suite are compiled for every edit.
inputs=[P('order'),P('oracle/join.py'),P('oracle/mutate.py'),P('oracle/laser_test.py'),
        P('oracle/check.py'),P('oracle/replay.lsrk'),P('audit.sh')]
inputs.extend(sorted(P('oracle').glob('*.jsonl')))
inputs.extend(sorted(P('vendor').rglob('*.*')))
inputs.extend(map(P,files))
def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()
def fingerprint():
    return hashlib.sha256((os.environ['K_PIN']+'\n'+digest(P(os.environ['LASER']))+'\n'+
    ''.join(str(path)+' '+digest(path)+'\n' for path in inputs)+digest(base/'vectors.lsrk')).encode()).hexdigest()
identity=fingerprint()
for file in ('invalid.log','compile-refusals.log','mutation-runs.tsv'):
    (base/file).unlink(missing_ok=True)
unexpected=[]
excused={key(row) for row in read(P('mutation-survivors.tsv')) if row['reason']}
totals=[]
for name in files:
    log=base/f'{name}.tsv'
    log.unlink(missing_ok=True)
    status=subprocess.call(['./audit.sh',name])
    rows=read(log)
    assert len(rows)==40,name
    survived=[r for r in rows if r['result']=='SURVIVED']
    assert all(r['result'] in ('SURVIVED','refused') for r in rows),name
    assert not status or survived,name
    for r in survived:
        if key(r) not in excused:
            unexpected.append(r)
            print("unexpected survivor",r)
            continue
        excused.remove(key(r))
    totals.append([name,len(rows),len(rows)-len(survived),len(survived)])
assert not unexpected and not excused,(unexpected,excused)
with (base/'mutations.tsv').open('w') as stream:
    writer=csv.writer(stream,delimiter='\t',lineterminator='\n')
    writer.writerow(['file','sampled','refused','equivalent'])
    writer.writerows(totals)
assert identity==fingerprint(), 'mutation inputs changed during sweep'
assert not (base/'invalid.log').exists()
with (base/'mutation-runs.tsv').open('w') as stream:
    writer=csv.writer(stream,delimiter='\t',lineterminator='\n')
    writer.writerow(['file','sampled','refused','equivalent','compiler','inputs_sha256','log_sha256'])
    for row in totals:
        writer.writerow(row+[os.environ['K_PIN'],identity,digest(base/(row[0]+'.tsv'))])
