"""Seed K faults without rebuilding unrelated math for placement probes."""
from pathlib import Path
import csv, hashlib, json, os, runpy
import writers

here=Path(__file__).resolve().parent
sweep=runpy.run_path(str(here/"sweep.py"))

def mutations(lead,body,fixture):
    marker="\n// Per-fixture mutation targets\n"
    def selected(tests):
        return lead.focus(body+marker,marker,tests).rstrip()+"\n"+tests
    old=selected(fixture.split("// Raw grid cases")[0])
    replay=selected(fixture)
    control=lead.work/'legacy.lsrk'
    control.write_text(old)
    passed=json.loads(lead.run(lead.laser,"test",control,"--json"))
    assert passed["ok"] and passed["arms"]==lead.arms
    jobs=[]
    for name,a,b in csv.reader((here/'mutations.tsv').open(),delimiter='\t'):
        assert body.count(a)==1 and a!=b,(name,body.count(a))
        src=old if old.count(a)==1 else replay
        assert src.count(a)==1,name
        p=lead.work/("fault_"+name+".lsrk")
        p.write_text(src.replace(a,b,1))
        jobs.append((name,p))
    # Hash the complete candidate and tests, the individual mutated
    # programs and scripts, and both tool pins before using any cache.
    h=hashlib.sha256((replay+lead.report['compiler_pin']+lead.report["rung1"]["compiler_sha256"]).encode())
    for file in [here/'run.py',here/'sweep.py',here/'controls.py',here/'mutations.tsv',
                 here.parents[1]/'oracle/writers.py',here.parents[1]/'oracle/test_report.py']:
        h.update(file.read_bytes())
    for name,p in jobs:
        h.update(name.encode())
        h.update(p.read_bytes())
    key=h.hexdigest()
    cache=lead.work/('grid-'+key+'.json')
    lead.stage["fault_input_sha256"]=key
    if cache.exists():
        stored=json.loads(cache.read_text())
        assert stored["key"]==key and stored["refused"]==[name for name,_ in jobs]
        lead.stage["commands"].extend(stored["commands"])
        lead.stage["cached_fault_run"]=True
        return stored["refused"]
    start=len(lead.stage["commands"])
    refused=writers.refuse(jobs,lead.run,lead.laser,lead.arms)
    cache.write_text(json.dumps(dict(key=key,refused=refused,commands=lead.stage["commands"][start:])))
    return refused

def verify_sweeps(lead=None):
    if lead is None:
        import check as lead
    arena=runpy.run_path(str(here/"arena.py"))
    history=json.loads((here/'sweeps/history.json').read_text())
    sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
    assert sha(here/'vectors.txt')==history['original']['oracle/vectors.txt']
    lead.stage['historical_receipt']=sha(here/'sweeps/history.json')
    hits=runpy.run_path(str(here/'guards.py'))['check'](lead)
    lead.stage['boundary_refusals']=hits
    results={}
    notes=list(csv.DictReader((here.parent/'mutation-survivors.tsv').open(),delimiter='\t'))
    for file in (here.parent/'SOURCES.txt').read_text().splitlines():
        unit=Path(file).stem
        path=here/'sweeps'/(unit+'.tsv')
        expected=path.with_suffix('.sha256').read_text().strip()
        previous=history['units'].get(unit)
        if previous:
            assert sha(here.parent/file)==previous['source'] and sha(path)==previous['result'],file
            assert expected==previous['summary']['hash']
        else:
            assert expected==arena['digest'](unit),unit
            arena['audit'](lead,unit)
        rows=list(csv.DictReader(path.open(),delimiter='\t'))
        assert rows
        summary=dict(hash=expected,seeded=len(rows),refused=0,equivalent=0,probes=0)
        for r in rows:
            assert r['file']=='grid/'+file
            if r['result']=='refused':
                summary['refused']+=1
            elif unit=='rows' and (r['line'],r['was'],r['became']) in hits:
                assert r['result']=='SURVIVED'
                summary['probes']+=1
            elif r['result']=='timeout' and unit=='placement' and r['source']=='if number==0: return 0':
                summary['probes']+=1
            else:
                assert r['result']=='SURVIVED' and any(n['file']==file and n['line']==r['line']
                    and n['change']==r['was']+' becomes '+r['became'] and n['reason'] for n in notes),r
                summary['equivalent']+=1
        if previous:
            assert summary==previous['summary']
        summary['historical']=bool(previous)
        summary['pin']=history['pin'] if previous else lead.report['compiler_pin']
        results[unit]=summary
    return results
