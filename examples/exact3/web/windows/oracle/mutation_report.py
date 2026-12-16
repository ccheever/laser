"""Fingerprint both tests and inputs at sweep time and on every verification."""
import csv, hashlib, json, os, sys
from collections import Counter
from pathlib import Path
from fault import select
from suite import assemble, tests

archive=Path('oracle/kmutate.tsv')
def digest(data):
    return hashlib.sha256(data).hexdigest()

def files(paths):
    return digest(''.join(str(p)+' '+digest(p.read_bytes())+'\n' for p in sorted(paths)).encode())

def common():
    facts=Path('../facts')
    names=(facts/'order').read_text().splitlines()
    shared=[Path('../active/walk.lsrk'),Path('../types.lsrk'),Path('../shared/plan_view.lsrk'),facts/'order',facts/'vendor/base/006/digest.lsrk']
    shared.extend(facts/p for p in names[:names.index('plan.lsrk')+1])
    scripts=['probe.py','pilot.py','pilot.rs','fault.py','suite.py','region_wire.py','replay.py','admission.py','ratchets.py','grouped.py','mutate.sh']
    return dict(pin=os.environ['K_PIN'],compiler=files(p for d in ('laser-ir','laser-syntax','laser-verify','laser-pilot')
            for p in (Path('../../../../crates')/d).rglob('*.rs')),
        scripts=files([Path('oracle')/p for p in scripts]+[Path('order')]),
        shared=files(shared),vendor=files(Path('vendor').rglob('*.lsrk')))

def stamp(path,body,fixtures,inputs):
    return dict(inputs,implementation=digest(path.read_bytes()),
        vectors=digest(select(path,False,body+fixtures).encode()),
        quick=digest(select(path,True,body+fixtures).encode()))

def inputs():
    return assemble(),tests({}),common()

def rows(path):
    with path.open() as f: return list(csv.DictReader(f,delimiter='\t'))

def consolidate(work,names):
    cases=[r for r in rows(archive) if r['file'] not in names and 'pin' in r]
    for name in names:
        batch=rows(work/(name+'.tsv'))
        assert batch and len(batch)<=40,name
        values=json.loads((work/(name+'.inputs')).read_text())
        values['rejected_at_compile']=len((work/(name+'.rejected')).read_text().splitlines())
        for row in batch:
            assert row['file']==name and row['result'].lower() in ('refused','survived'),row
            cases.append(dict(row,**values))
    with archive.open('w') as fp:
        writer=csv.DictWriter(fp,list(cases[0]),delimiter='\t',lineterminator='\n')
        writer.writeheader()
        writer.writerows(sorted(cases,key=lambda row:row['file']))

def verify():
    samples=rows(archive)
    source=inputs()
    names={p.name for p in Path().glob('*.lsrk')}
    assert names=={r['file'] for r in samples}
    compile_errors=0
    for name in sorted(names):
        want=stamp(Path(name),*source)
        cases=[r for r in samples if r['file']==name]
        assert 0<len(cases)<=40,name
        rejected,={int(r['rejected_at_compile']) for r in cases}
        assert 0<=rejected<=sum(r['result']=='refused' for r in cases)
        compile_errors+=rejected
        for row in cases:
            for key,value in want.items(): assert row[key]==value,(name,key,'stale sweep')
    survivors={(r['file'],r['line'],r['was'],r['became']) for r in samples if r['result'].lower()=='survived'}
    reasons=Path('mutation-survivors.tsv')
    notes=rows(reasons) if reasons.exists() else []
    assert survivors=={(r['file'],r['line'],r['was'],r['became']) for r in notes if r['reason']},survivors
    assert all(r['result'].lower() in ('refused','survived') for r in samples)
    return dict(command='bash oracle/mutate.sh',file=str(archive),sha256=digest(archive.read_bytes()),
        refused=sum(r['result']=='refused' for r in samples),compiler_rejected=compile_errors,equivalent=sum(r['result']=='SURVIVED' for r in samples),faults_by_file=dict(Counter(r['file'] for r in samples)),
        pins=dict(Counter(r['pin'] for r in samples)))
if __name__=='__main__':
    if sys.argv[1]=='stamp':
        from fault import stage
        values=inputs()
        path=Path(sys.argv[2])
        if len(sys.argv)>3: stage(Path(sys.argv[3]),path,values[0]+values[1])
        print(json.dumps(stamp(path,*values)))
    elif sys.argv[1]=='archive': consolidate(Path(sys.argv[2]),sys.argv[3:])
    else: print(verify())
