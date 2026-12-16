"""Audit just the holds files with the lead's isolated replay command."""
import csv
import hashlib
import json
import os
from pathlib import Path
import subprocess


def inputs():
    paths = [Path('types.lsrk'),Path('shared/loan.lsrk'),Path('holds/mutation-survivors.tsv')]
    paths.extend(Path(p) for p in ['shared/groups/fields.lsrk','holds/oracle/adapter/slots.rs',
                                   'holds/oracle/slot_check.py','holds/oracle/initial-audit.json'])
    for glob in ['holds/*.lsrk','holds/oracle/*.lsrk','holds/oracle/*.txt','holds/oracle/*.csv',
                 'oracle/*.py','oracle/holds/*.*','oracle/base/*.csv','oracle/base/*.lsrk',
                 'vendor/**/*.lsrk']:
        paths.extend(sorted(Path('.').glob(glob)))
    h=hashlib.sha256()
    for path in paths:
        h.update(str(path).encode()+b'\0'+hashlib.sha256(path.read_bytes()).digest())
    return dict(compiler_pin=os.environ.get('K_PIN') or os.environ['LASER_PIN'],
                rust_pin=os.environ['EXACT3_PIN'],inputs_sha256=h.hexdigest())


def audit(work):
    os.environ['TMPDIR']=str(work)
    notes=set()
    with Path('holds/mutation-survivors.tsv').open() as f:
        for row in csv.DictReader(f,delimiter='\t'):
            assert row['reason']
            notes.add(tuple(row[k] for k in ('file','line','was','became')))
    result=dict(inputs(),command='./check.sh audit',seed=1,maximum=40,files={})
    prior=json.loads(Path('holds/oracle/initial-audit.json').read_text())
    unknown=[]
    for file in sorted(Path('holds').glob('*.lsrk')):
        previous=prior['files'].get(str(file),{})
        if (previous.get('sha256')==hashlib.sha256(file.read_bytes()).hexdigest()
                and prior['compiler_pin']==result['compiler_pin'] and prior['rust_pin']==result['rust_pin']):
            result['files'][str(file)]=dict(previous,origin='oracle/initial-audit.json')
            continue
        target=work/(file.stem+'.tsv')
        target.unlink(missing_ok=True)
        runner='python3 -B oracle/mutation.py '+str(file)
        if file.stem=='owner':
            runner='python3 -B holds/oracle/slot_check.py'
        if (Path(os.environ.get('LANE_ROOT',''))/'lane-env.sh').exists():
            runner='source "$LANE_ROOT/lane-env.sh" && '+runner
        args=['kmutate',file,'--root','.', '--run',runner,'--jobs','1','--timeout','90',
              '--seed','1','--max','40','--out',target]
        status=subprocess.run(args).returncode
        with target.open() as f:
            rows=list(csv.DictReader(f,delimiter='\t'))
        assert rows
        survivors=[]
        for row in rows:
            if row['result']=='refused':
                continue
            key=tuple(row[k] for k in ('file','line','was','became'))
            if row['result']!='SURVIVED' or key not in notes:
                unknown.append(row)
            survivors.append(key)
        assert status==int(bool(survivors))
        result['files'][str(file)]=dict(seeded=len(rows),refused=len(rows)-len(survivors),
                                       equivalent=survivors)
    if unknown:
        raise ValueError(unknown)
    assert result['inputs_sha256']==inputs()['inputs_sha256']
    Path('holds/audit.json').write_text(json.dumps(result,indent=2)+'\n')
    return result
