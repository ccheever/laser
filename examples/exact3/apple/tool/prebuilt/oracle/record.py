"""Write check results, including failed integration tests."""
import csv, hashlib, json, os, re
from pathlib import Path

def mutations(w,collect=False):
    faults=[]
    files=Path('order').read_text().splitlines()+['stages.lsrk']
    if not collect:
        faults=list(csv.DictReader(Path('oracle/mutations.tsv').open(),delimiter='\t'))
        assert {Path(r['file']).name for r in faults}==set(files)
    for name in files if collect else []:
        report=w/(name+'.tsv')
        rows=list(csv.DictReader(report.open(),delimiter='\t'))
        assert 0<len(rows)<=40, report
        assert all(Path(r['file']).name==name for r in rows)
        faults.extend(rows)
    if collect:
      with Path('oracle/mutations.tsv').open('w') as f:
        writer=csv.DictWriter(f,fieldnames=list(faults[0]),delimiter='\t',lineterminator='\n')
        writer.writeheader()
        writer.writerows(faults)
    def key(r):
        return tuple(r[k] for k in ('file','line','was','became'))
    allowed={key(r) for r in csv.DictReader(Path('mutation-survivors.tsv').open(),delimiter='\t') if r['reason']}
    survivors=[r for r in faults if r['result']=='SURVIVED']
    refused=sum(r['result']=='refused' for r in faults)
    invalid=[r for r in faults if r['result']!='refused' and (r['result']!='SURVIVED' or key(r) not in allowed)]
    return dict(commands=['original commands in oracle/baseline.json','kmutate FILE --root . --seed 17 --jobs 2 --max 8 --fast FAST --run "FAST full" (FAST in oracle/mutation-pins.json)'],
        files=len(files),seed=17,seeded=len(faults),refused=refused,survived=len(survivors),unexplained=invalid)

def joined(graph,checks):
    return dict(command=graph['command'],groups=graph['groups'],sources=len(graph['order']),
        sha256=graph['sha256'],approved=graph['approved'],residual=graph['residual'],
        comparison="rustc --edition=2021 -Awarnings wire.rs -L. -lstatic=at -o wire && ./wire",wire_checks=checks)

def save(data):
    data['coverage']={}
    for r in csv.DictReader(open('coverage.csv')):
        item=data['coverage'].setdefault(r['rung'],dict(files=0,lines=0))
        item['files']+=1
        item['lines']+=int(r['rust_lines'])
    data['group_sources']={f:hashlib.sha256(Path(f).read_bytes()).hexdigest() for f in Path('order').read_text().splitlines()}
    def summary(r):
        item={k:r[k] for k in ('command','passed','failed','ignored')}
        item['status']=r['exit']
        refusal=re.search(r"Swift has [0-9]+ lines, ceiling [0-9]+",r.get('output',''))
        if refusal: item['refusal']=refusal[0]
        return item
    data['rung3']=dict(qualified=False,reference_control=summary(data['stock_ratchet']),
        tests=[summary(r) for r in [data['focused'],*data['integration'].values()]],excluded='terminating_an_exited_process_is_done_and_a_refused_signal_is_not targets PID 1',
        blocked=['Incomplete provider paths and remaining Rust bodies','Missing interactive simulator coverage','Apple tool Swift line ceiling failed in Rust and the linked build'])
    Path('evidence.json').write_text(json.dumps(data,indent=2)+'\n')
