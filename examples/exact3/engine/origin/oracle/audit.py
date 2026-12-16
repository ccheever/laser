"""Replay kmutate's default sample for each implementation using the committed oracle."""
from pathlib import Path
import csv, hashlib, os, subprocess, sys
from fault import program

def fingerprint(module):
    # Include exactly the K under mutation and the vectors executed by fault.py.
    _,tests=program(module)
    return hashlib.sha256(Path(module+'.lsrk').read_bytes()+b'\0'+tests.encode()).hexdigest()

def previous():
    with Path('oracle/mutation-results.tsv').open() as f:
        return list(csv.DictReader(f,delimiter='\t'))


def audit(directory, regenerate=True):
    directory.mkdir(exist_ok=True,parents=True)
    modules=sorted(p.stem for p in Path('.').glob('*.lsrk') if p.stem!='types')
    saved=previous()
    rows=[]
    for module in modules:
        report=directory/(module+'.tsv')
        digest=fingerprint(module)
        prior=[r for r in saved if r['file']==module+'.lsrk']
        if prior and all(r.get('pin') and r.get('sha256')==digest for r in prior):
            rows.extend(prior)
            continue
        if regenerate:
            report.unlink(missing_ok=True)
            result=subprocess.run(['kmutate',module+'.lsrk','--root','.',
                '--run','python3 oracle/fault.py '+module,'--out',report])
            if result.returncode not in (0,1): result.check_returncode()
        with report.open() as f:
            faults=list(csv.DictReader(f,delimiter='\t'))
        assert faults and all(f['file']==module+'.lsrk' for f in faults),module
        for fault in faults:
            fault.update(pin=os.environ['LASER_PIN'],sha256=digest)
        rows.extend(faults)
    survivors={(f['file'],f['line'],f['was'],f['became']) for f in rows if f['result']=='SURVIVED'}
    with Path('mutation-survivors.tsv').open() as f:
        explained={(r['file'],r['line'],r['was'],r['became']) for r in csv.DictReader(f,delimiter='\t') if r['reason']}
    assert survivors==explained,(survivors,explained)
    assert all(f['result'] in ('refused','SURVIVED') for f in rows)
    with (directory/'mutation-results.tsv').open('w') as f:
        w=csv.DictWriter(f,list(rows[0]),delimiter='\t',lineterminator='\n')
        w.writeheader()
        w.writerows(rows)
    print(len(modules),'modules,',len(rows),'faults,',len(rows)-len(survivors),'refused,',len(survivors),'equivalent')

if __name__=='__main__':
    audit(Path(os.environ['TMPDIR'])/'mutations')
