"""Per-file mutation reports. Never turn an archived sweep into a new run."""
import csv
import hashlib
import json
import os
from pathlib import Path
import subprocess


HERE = Path('holds/oracle/review')
OUTPUT = Path('holds/audit.json')
HISTORY = HERE/'history.json'
CASES = {
    'owner': ['holds/stack.lsrk', HERE/'slots.lsrk', 'holds/oracle/adapter/slots.rs',
              'holds/oracle/slot_check.py', 'oracle/holds/session.rs'],
    'guard': ['shared/loan.lsrk','shared/slot.lsrk', HERE/'offset.lsrk',
              'holds/oracle/replay.lsrk', 'holds/oracle/vectors.csv'],
    'notice': ['holds/location.lsrk','holds/refusal.lsrk','oracle/holds/advice.lsrk',
               'oracle/base/vectors.csv', HERE/'notice.lsrk'],
}


def fingerprint(paths):
    h=hashlib.sha256()
    for path in sorted(set(map(Path,paths))):
        h.update(str(path).encode()+b'\0'+hashlib.sha256(path.read_bytes()).digest())
    return h.hexdigest()


def inputs():
    pins=dict(compiler_pin=os.environ.get('K_PIN') or os.environ['LASER_PIN'],
              rust_pin=os.environ['EXACT3_PIN'])
    common=['types.lsrk','shared/groups/fields.lsrk',*Path('vendor').rglob('*.lsrk')]
    library=['oracle/run.py','oracle/records.py','oracle/dependencies.py','oracle/test_report.py',
             HERE/'replay.py']
    hashes={}
    for name,extra in CASES.items():
        file='holds/'+name+'.lsrk'
        hashes[file]=fingerprint([file,*common,*library,*extra])
    # History retains its original compiler, script digest and revision.
    # Bind it only to the unchanged files and fixed observations here.
    old=json.loads(HISTORY.read_text())
    for file,info in old.items():
        assert info['source_sha256']==hashlib.sha256(Path(file).read_bytes()).hexdigest(),file
    assert set(old)|set(hashes)==set(map(str,Path('holds').glob('*.lsrk')))
    archive=fingerprint([HISTORY,*common,*old,'oracle/holds/vectors.csv',
                         'oracle/base/vectors.csv','holds/oracle/vectors.csv'])
    return dict(**pins,archive_sha256=archive,files_sha256=hashes)


def validate(result):
    assert all(result[k]==v for k,v in inputs().items()), 'mutation inputs changed'
    assert set(result['files'])==set(result['files_sha256'])
    notes=set()
    with Path('holds/mutation-survivors.tsv').open() as f:
        for row in csv.DictReader(f,delimiter='\t'):
            assert row['reason']
            notes.add(tuple(row[k] for k in ('file','line','was','became')))
    for info in [*result['files'].values(),*json.loads(HISTORY.read_text()).values()]:
        assert 0 < info['seeded']==info['refused']+len(info['equivalent']) <= 40
        if info.get('revision') is None:
            assert info['seeded']==40
        for item in info['equivalent']:
            assert tuple(item) in notes,item
    return result


def read(target,file):
    with target.open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    assert len(rows)==40
    survivors=[]
    for row in rows:
        assert row['file']==file and row['result'] in ('refused','SURVIVED'),row
        if row['result']=='SURVIVED':
            survivors.append([row[k] for k in ('file','line','was','became')])
    return dict(seeded=len(rows),refused=len(rows)-len(survivors),equivalent=survivors)


def sweep(work,file):
    stem=Path(file).stem
    target=work/(stem+'.tsv')
    target.unlink(missing_ok=True)
    runner='python3 -B holds/oracle/review/replay.py '+stem
    if (Path(os.environ['LANE_ROOT'])/'lane-env.sh').exists():
        runner='source "$LANE_ROOT/lane-env.sh" && '+runner
    args=['kmutate',file,'--root','.', '--fast',runner+' fast','--run',runner+' full',
          '--jobs','1','--timeout','90','--seed','1','--max','40','--out',target]
    status=subprocess.run(args).returncode
    result=read(target,file)
    assert status==int(bool(result['equivalent']))
    return result


def audit(work):
    os.environ['TMPDIR']=str(work)
    result=dict(inputs(),command='./check.sh audit',seed=1,maximum=40,fast=True,files={},
                historical=str(HISTORY))
    prior=json.loads(OUTPUT.read_text()) if OUTPUT.exists() else {}
    for file,digest in result['files_sha256'].items():
        same=all(prior.get(k)==result[k] for k in ('compiler_pin','rust_pin','seed','maximum','fast'))
        if same and prior['files_sha256'].get(file)==digest:
            info=prior['files'][file]
        else:
            info=sweep(work,file)
        result['files'][file]=info
    OUTPUT.write_text(json.dumps(validate(result),indent=2)+'\n')
    return result
