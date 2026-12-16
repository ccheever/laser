"""Seed K faults without rebuilding unrelated math for placement probes."""
from pathlib import Path
import csv, hashlib, json, os, runpy
import writers

here=Path(__file__).resolve().parent
sweep=runpy.run_path(str(here/"sweep.py"))

def mutations(lead,body,fixture):
    old=sweep['replay']('names')
    control=lead.work/'legacy.lsrk'
    control.write_text(old)
    passed=json.loads(lead.run(lead.laser,"test",control,"--json"))
    assert passed["ok"] and passed["arms"]==lead.arms
    jobs=[]
    for name,a,b in csv.reader((here/'mutations.tsv').open(),delimiter='\t'):
        assert body.count(a)==1 and a!=b,(name,body.count(a))
        src=old if old.count(a)==1 else body+'\n'+fixture
        p=lead.work/("fault_"+name+".lsrk")
        p.write_text(src.replace(a,b,1))
        jobs.append((name,p))
    return writers.refuse(jobs,lead.run,lead.laser,lead.arms)

def verify_sweeps():
    results={}
    notes=list(csv.DictReader((here.parent/'mutation-survivors.tsv').open(),delimiter='\t'))
    for file in (here.parent/'SOURCES.txt').read_text().splitlines():
        unit=Path(file).stem
        path=here/'sweeps'/(unit+'.tsv')
        expected=path.with_suffix('.sha256').read_text().strip()
        assert expected==sweep['digest'](unit), 'rerun grid/oracle/sweep.py '+unit
        rows=list(csv.DictReader(path.open(),delimiter='\t'))
        assert rows
        summary=dict(hash=expected,seeded=len(rows),refused=0,equivalent=0,probes=0)
        for r in rows:
            assert r['file']=='grid/'+file
            if r['result']=='refused':
                summary['refused']+=1
            elif r['result']=='timeout' and unit=='placement' and r['source']=='if number==0: return 0':
                summary['probes']+=1
            else:
                assert r['result']=='SURVIVED' and any(n['file']==file and n['line']==r['line']
                    and n['change']==r['was']+' becomes '+r['became'] and n['reason'] for n in notes),r
                summary['equivalent']+=1
        results[unit]=summary
    return results
