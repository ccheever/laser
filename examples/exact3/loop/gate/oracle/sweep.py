"""Mutate only a disposable source tree. Use the recorded Rust answers."""
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import json
import csv

files=Path('order').read_text().splitlines()
support=[Path('order'),Path('vendor/base/text.lsrk'),Path('oracle/state.lsrk'),
         Path('oracle/replay.py'),Path('oracle/sweep.py'),Path('oracle/check.py')]
support.extend(sorted(Path('oracle').glob('*.json')))
support.extend(map(Path,files))


def digest():
    h=hashlib.sha256(os.environ['K_PIN'].encode())
    for f in support:
        h.update(str(f).encode()+b'\0'+hashlib.sha256(f.read_bytes()).digest())
    return h.hexdigest()


def replay():
    import check
    check.work=Path.cwd()
    shutil.copy('vendor/base/text.lsrk','text.lsrk')
    print(check.replay(check.source(),reject='broken' in sys.argv))


def sweep():
    original=digest()
    tmp=Path(os.environ['CARGO_TARGET_DIR'])/'gate'
    with tempfile.TemporaryDirectory(dir=tmp) as d:
        root=Path(d)
        for f in support:
            (root/f).parent.mkdir(parents=True,exist_ok=True)
            shutil.copy(f,root/f)
        command = ['python3','-B','oracle/sweep.py','replay']
        subprocess.run(command,cwd=root,check=True)
        probe=root/'command.lsrk'
        probe.write_text(probe.read_text().replace('b"--doc"', 'b"--BAD"'))
        bad=subprocess.run(command+['broken'],cwd=root,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        assert bad.returncode==0 and int(bad.stdout)>0,bad.stdout[-400:]
        shutil.copy('command.lsrk',probe)
        for name in files:
            out=tmp/(name+'.tsv')
            if out.exists():
                out.unlink()
            args=['kmutate',name,'--root',str(root),'--run','python3 -B oracle/sweep.py replay',
                  '--max','40','--jobs','2','--out',str(out)]
            result=subprocess.run(args,cwd=root,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            (tmp/(name+'.log')).write_text(result.stdout)
            print(name,result.returncode,result.stdout[-650:],flush=True)
            if not out.exists():
                raise RuntimeError(name)
    assert original==digest(), 'changed inputs during sweep'
    report={'digest':original,'files':{}}
    for name in files:
        rows=list(csv.DictReader((tmp/(name+'.tsv')).open(),delimiter='\t'))
        assert rows and len(rows)<=40
        survived=[[r['file'],r['line'],r['was'],r['became']] for r in rows if r['result']=='SURVIVED']
        report['files'][name]=dict(seeded=len(rows),refused=len(rows)-len(survived),survived=survived)
        assert all(r['result'] in ('SURVIVED','refused','REFUSED') for r in rows),rows[0]
    (tmp/'sweep-result.txt').write_text(json.dumps(report,indent=2)+'\n')
    print(report)


def verify():
    evidence=json.loads(Path('oracle/sweep-result.txt').read_text())
    assert evidence['digest']==digest(), 'Re-run python3 -B oracle/sweep.py after a source change'
    assert sorted(evidence['files'])==sorted(files)
    explanations=list(csv.DictReader(Path('mutation-survivors.tsv').open(),delimiter='\t'))
    known=[[r['file'],r['line'],r['was'],r['became']] for r in explanations if r['reason']]
    for item in evidence['files'].values():
        assert item['seeded']==item['refused']+len(item['survived'])
        for fault in item['survived']:
            assert fault in known, fault
    return evidence



if __name__=='__main__':
    if 'replay' in sys.argv:
        replay()
    else:
        sweep()
