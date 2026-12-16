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
def fingerprint(pin,binary,vectors):
    data=pin+'\n'+binary+'\n'+''.join(str(path)+' '+digest(path)+'\n' for path in inputs)+vectors
    return hashlib.sha256(data.encode()).hexdigest()

def current():
    return os.environ['K_PIN'],digest(P(os.environ['LASER'])),digest(base/'vectors.lsrk')

verify=sys.argv[1:]==['verify']
if verify:
    receipts=read(P('mutation-runs.tsv'))
    assert [r['file'] for r in receipts]==files
    # The binary and generated replay belong to the recorded run. A new
    # host can validate that run without claiming it as a new sample.
    pins={(r['compiler'],r['compiler_sha256'],r['vectors_sha256']) for r in receipts}
    recorded,=pins
    identity=fingerprint(*recorded)
    directory=P('oracle/mutations')
else:
    recorded=current()
    identity=fingerprint(*recorded)
    directory=base
    for file in ('invalid.log','compile-refusals.log','mutation-runs.tsv'):
        (base/file).unlink(missing_ok=True)

unexpected=[]
excused={key(row) for row in read(P('mutation-survivors.tsv')) if row['reason']}
totals=[]
columns=['file','sampled','refused','equivalent']
for i,name in enumerate(files):
    log=directory/f'{name}.tsv'
    if verify:
        receipt=receipts[i]
        assert receipt['inputs_sha256']==identity,'mutation inputs changed, rerun ./check.sh audit'
        assert receipt['log_sha256']==digest(log),log
    else:
        log.unlink(missing_ok=True)
        status=subprocess.call(['./audit.sh',name])
    rows=read(log)
    assert len(rows)==40 and all(r['file']==name for r in rows),name
    survived=[r for r in rows if r['result']=='SURVIVED']
    assert all(r['result'] in ('SURVIVED','refused') for r in rows),name
    if not verify:
        assert not status or survived,name
    for r in survived:
        if key(r) not in excused:
            unexpected.append(r)
            print("unexpected survivor",r)
            continue
        excused.remove(key(r))
    totals.append([name,len(rows),len(rows)-len(survived),len(survived)])
    if verify:
        assert [receipt[k] for k in columns]==list(map(str,totals[-1])),name
assert not unexpected and not excused,(unexpected,excused)
if verify:
    print('verified recorded sample',recorded[0],sum(r[1] for r in totals),'edits',
          sum(r[2] for r in totals),'refused',sum(r[3] for r in totals),'equivalent')
    sys.exit()

with (base/'mutations.tsv').open('w') as stream:
    writer=csv.writer(stream,delimiter='\t',lineterminator='\n')
    writer.writerow(columns)
    writer.writerows(totals)
assert identity==fingerprint(*current()), 'mutation inputs changed during sweep'
assert not (base/'invalid.log').exists()
with (base/'mutation-runs.tsv').open('w') as stream:
    writer=csv.writer(stream,delimiter='\t',lineterminator='\n')
    writer.writerow(columns+['compiler','inputs_sha256','log_sha256','compiler_sha256','vectors_sha256'])
    for row in totals:
        writer.writerow(row+[recorded[0],identity,digest(base/(row[0]+'.tsv')),*recorded[1:]])
