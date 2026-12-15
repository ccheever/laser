"""Reject timeouts and unexplained survivors, and retain the raw outcomes."""
import csv
import json
import os
from pathlib import Path
import sys

def rows(path):
    with path.open() as handle:
        return list(csv.DictReader(handle,delimiter='\t'))

def key(row):
    return tuple(row[k] for k in ('file','line','was','became'))

def validate(path,name,n):
    allowed={key(r) for r in rows(Path('mutation-survivors.tsv')) if r['reason']}
    report=rows(path)
    assert len(report)==n,(path,n,len(report))
    lines=Path(name).read_text().splitlines()
    for item in report:
        assert item['file']==name
        assert lines[int(item['line'])-1].strip().startswith(item['source']),item
        assert item['result']=='refused' or (item['result']=='SURVIVED' and key(item) in allowed),item
    return report

if len(sys.argv)>1:
    validate(Path(sys.argv[1]),sys.argv[2],int(sys.argv[3]))
else:
    work=Path(os.environ['CARGO_TARGET_DIR'])/'locations'
    files=[Path('digest.lsrk'),*sorted(Path('map').glob('*.lsrk')),*sorted(Path('queries').glob('*.lsrk')),Path('support/loc_store.lsrk'),Path('support/loc_members.lsrk')]
    outcomes=[]
    for f in files:
        batch=validate(work/(f.stem+'.tsv'),str(f),40 if f.stem=='digest' else 4)
        outcomes.extend(batch)
    with open('oracle/mutations.tsv','w') as out:
        writer=csv.DictWriter(out,fieldnames=list(outcomes[0]),delimiter='\t',lineterminator='\n')
        writer.writeheader()
        writer.writerows(outcomes)
    path=Path(os.environ.get('LOC_EVIDENCE','evidence.json'))
    data=json.loads(path.read_text())
    data['audit']=dict(compiler_pin=os.environ['K_PIN'],command='./check.sh audit',seed=1,files=len(files),sampled=len(outcomes),
                       refused=sum(r['result']=='refused' for r in outcomes),
                       survived=[key(r) for r in outcomes if r['result']=='SURVIVED'],
                       explanations='mutation-survivors.tsv',results='oracle/mutations.tsv')
    print(data['audit'])
    path.write_text(json.dumps(data,indent=2)+'\n')
