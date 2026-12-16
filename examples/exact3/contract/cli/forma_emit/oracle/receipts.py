"""Check the recorded fault runs, without executing them on every replay."""
from pathlib import Path
import csv,hashlib,json,os,sys,tempfile
import deps,fast

def digest(data):
    return hashlib.sha256(data).hexdigest()

def hashes(items):
    return {str(p):digest(p.read_bytes()) for p in sorted(items) if p.is_file()}

def inspect():
    paths=[Path(p) for p in ('imports','order','check.sh','mutation-survivors.tsv')]
    for pattern in ['*.lsrk','vendor/**/*','oracle/*.py','oracle/*.lsrk','oracle/cases/*.lsrk',
                    'oracle/*.sh','oracle/*.txt']:
        paths.extend(p for p in Path('.').glob(pattern)
                     if '__pycache__' not in p.parts and not p.name.endswith(('-failures.txt','-icon.txt','.pyc')))
    with tempfile.TemporaryDirectory() as d:
        deps.stage(Path(d))
        shared={p.name:digest(p.read_bytes()) for p in Path(d).glob('*.lsrk')}
    followup=Path('oracle/audit/a2-guards.json')
    paths.append(followup)
    guards=json.loads(followup.read_text())
    pin=os.environ.get('K_PIN') or os.environ['LASER_PIN']
    assert guards['compiler_pin']==pin
    control,*faults=guards['rungs']['2']
    assert control['exit']==0 and control['passed']==control['total']>0
    reasons={(r['file'],r['line'],r['change']) for r in
             csv.DictReader(open('mutation-survivors.tsv'),delimiter='\t') if r['reason']}
    summary={}
    for name in ['sort','export','parts']:
        tsv=Path('oracle/audit/a2-'+name+'.tsv')
        records=list(csv.DictReader(tsv.open(),delimiter='\t'))
        assert records and len(records)<=40
        additional=0
        for row in records:
            assert row['file']==name+'.lsrk' and row['result'] in ['refused','SURVIVED'],row
            if row['result']=='SURVIVED':
                before=row['source']
                after=before.replace(row['was'],row['became'],1)
                if (row['file'],row['line'],row['was']+' to '+row['became']) in reasons:
                    continue
                assert any(f['file']==name and f['refused'] and f['exit']==1
                           and f['passed']<f['total']==control['total'] and f['fault'][0] in before
                           and before.replace(*f['fault'],1)==after for f in faults),row
                additional+=1
        # Keep the exact program sampled by kmutate distinct from the
        # follow-up regressions added after its original verdict.
        program=fast.source(name)
        followups={'export':'directory_header','parts':'second_pair'}
        sampled=program
        if name in followups:
            case=Path('oracle/cases/'+name+'.lsrk').read_text()
            extra=case[case.index('\npub fn test_cli_fe_'+followups[name]):]
            assert program.count(extra)==1
            sampled=program.replace(extra,'')
        summary[name]=dict(seed=1,maximum=40,jobs=2,attempts=len(records),followup_refused=additional,
            sampled_program=digest(sampled.encode()),
            refused=sum(r['result']=='refused' for r in records),
            fast_program=digest(fast.source(name).encode()),receipt=digest(tsv.read_bytes()))
    return dict(compiler=os.environ.get('K_PIN') or os.environ['LASER_PIN'],
                files=hashes(paths),staged=shared,samples=summary)

if __name__=='__main__':
    path=Path('oracle/audit/current.json')
    actual=inspect()
    if sys.argv[1:]==['record']:
        path.write_text(json.dumps(actual,sort_keys=True,indent=2)+'\n')
    expected=json.loads(path.read_text())
    if actual!=expected:
        for group in ('files','samples','staged'):
            for name in sorted(set(actual[group])|set(expected[group])):
                if actual[group].get(name)!=expected[group].get(name):
                    print('changed mutation input',group,name)
        if actual['compiler']!=expected['compiler']: print('changed compiler pin')
        raise SystemExit('mutation evidence is stale')
    print('mutation evidence matched',actual['compiler'],len(actual['files']),'inputs',len(actual['staged']),'staged modules')
    for name,row in actual['samples'].items():
        print(name,row['refused'],'of',row['attempts'],'initially refused,',row['followup_refused'],'refused on follow-up')
