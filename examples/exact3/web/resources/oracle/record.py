"""Validate mutation receipts against the actual staged inputs before reporting."""
import csv, json, os
from pathlib import Path as P
import check, audit

def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f, delimiter='\t'))

def validate():
    pins=json.loads(audit.pins.read_text())
    check.mode='audit'
    cases=check.vectors()
    same=rows(P('mutation-survivors.tsv'))
    answer={}
    for path in sorted(P('.').glob('*.lsrk')):
        tests,fast=audit.inputs(path,cases)
        current=audit.receipt(path,tests,fast)
        assert pins[path.stem]==current,f'run ./check.sh audit {path}'
        faults=rows(audit.out/(path.stem+'.tsv'))
        assert len(faults)==40
        for f in faults:
            assert f['file']==path.name
            if f['result']=='refused': continue
            assert f['result']=='SURVIVED',f
            match,=[r for r in same if all(f[k]==r[k] for k in ('file','line','was','became'))]
            assert match['reason'].strip()
        answer[path.name]=dict(source=current['source'],seeded=len(faults),
            refused=sum(f['result']=='refused' for f in faults),
            equivalent=sum(f['result']=='SURVIVED' for f in faults))
    return dict(command='./check.sh audit',seed=1,max_per_source=40,jobs=2,
                pin=os.environ['K_PIN'],files=answer,hashes=audit.digest(audit.pins.read_bytes()),
                joined=audit.digest((check.work/'webresources.lsrk').read_bytes()))

if __name__=='__main__':
    check.prepare()
    path=P('evidence.json')
    report=json.loads(path.read_text())
    assert report['compiler_pin']==os.environ['K_PIN'] and report['rust_pin']==os.environ['EXACT3_PIN']
    report['audit']=validate()
    path.write_text(json.dumps(report,indent=2)+'\n')
