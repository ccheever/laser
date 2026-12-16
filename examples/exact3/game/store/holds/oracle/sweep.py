"""Per-file mutation reports. Never turn an archived sweep into a new run."""
import csv
import hashlib
import json
import os
from pathlib import Path
import subprocess
import runpy


HERE = Path('holds/oracle/review')
OUTPUT = Path('holds/audit.json')
STACK_TESTS = ['oracle/owners.py','oracle/bounded.py','oracle/holds/vectors.csv',
               'oracle/holds/replay.lsrk',HERE/'lending.lsrk']
EXTENDED = {
    'stack': STACK_TESTS,
    'bounded': [*STACK_TESTS,'holds/stack.lsrk','oracle/holds/capacity.lsrk'],
    'presence': ['holds/oracle/replay.lsrk','holds/oracle/vectors.csv','holds/guard.lsrk',
                 'holds/location.lsrk','shared/loan.lsrk','shared/slot.lsrk'],
    'location': ['holds/oracle/replay.lsrk'],
    'refusal': ['oracle/holds/advice.lsrk','oracle/base/vectors.csv'],
}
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
    for name,extra in EXTENDED.items():
        file='holds/'+name+'.lsrk'
        hashes[file]=fingerprint([file,*common,*library[:-1],HERE/'extended.py',*extra])
    file='holds/conditional.lsrk'
    hashes[file]=fingerprint([file,*common,*library[:-1],'holds/guard.lsrk',
        'shared/loan.lsrk','shared/slot.lsrk','shared/groups/callbacks.lsrk',
        'holds/oracle/conditional/quick.py','holds/oracle/conditional/replay.lsrk'])
    assert set(hashes)==set(map(str,Path('holds').glob('*.lsrk')))
    return dict(**pins,files_sha256=hashes)


def replay_digest(file):
    stem=Path(file).stem
    script='extended' if stem in EXTENDED else 'replay'
    program=runpy.run_path(str(HERE/(script+'.py')))['program'](stem)
    if script=='replay':
        program=program[0]
    return hashlib.sha256(program.encode()).hexdigest()


def validate(result):
    assert all(result[k]==v for k,v in inputs().items()), 'mutation inputs changed'
    assert set(result['files'])==set(result['files_sha256'])
    notes=set()
    with Path('holds/mutation-survivors.tsv').open() as f:
        for row in csv.DictReader(f,delimiter='\t'):
            assert row['reason']
            notes.add(tuple(row[k] for k in ('file','line','was','became')))
    for file,info in result['files'].items():
        assert 0 < info['seeded']==info['refused']+len(info['equivalent']) <= 40
        expected={'holds/location.lsrk':36,'holds/conditional.lsrk':22}
        assert info['seeded']==expected.get(file,40)
        # The common driver changed while importing callbacks. Keep the
        # original sweep hashes and recheck the actual K and replay vectors.
        if 'retained' in info:
            assert info['retained']['program_sha256']==replay_digest(file),file
        for item in info['equivalent']:
            assert tuple(item) in notes,item
    return result


def read(target,file):
    with target.open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    assert 0<len(rows)<=40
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
    script='extended' if stem in EXTENDED else 'replay'
    runner=f'python3 -B holds/oracle/review/{script}.py {stem}'
    if stem=='conditional':
        runner='python3 -B holds/oracle/conditional/quick.py'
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
    result=dict(inputs(),command='./check.sh audit',seed=1,maximum=40,fast=True,files={})
    prior=json.loads(OUTPUT.read_text()) if OUTPUT.exists() else {}
    for file,digest in result['files_sha256'].items():
        same=all(prior.get(k)==result[k] for k in ('compiler_pin','rust_pin','seed','maximum','fast'))
        if same and prior['files_sha256'].get(file)==digest:
            print('Verified cached inputs',file,flush=True)
            info=prior['files'][file]
        else:
            print('Sweeping',file,flush=True)
            info=sweep(work,file)
        result['files'][file]=info
    (work/'sweep-results.json').write_text(json.dumps(result,indent=2)+'\n')
    OUTPUT.write_text(json.dumps(validate(result),indent=2)+'\n')
    return result
