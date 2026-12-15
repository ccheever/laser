from pathlib import Path
import os,csv
def rows(p):
    with open(p) as f:return list(csv.DictReader(f,delimiter='\t'))
work=Path(os.environ['CC_WORK'])
keys=['file','line','was','became']
known={tuple(r[k] for k in keys) for r in rows('mutation-survivors.tsv') if r['reason']}
for f in Path("modules").read_text().split():
    if f.startswith('vendor/'):continue
    report=rows(work/(f+'.tsv'))
    assert report
    for r in report:
        if r['result']=='refused':continue
        assert r['result']=='SURVIVED' and tuple(r[k] for k in keys) in known,r
