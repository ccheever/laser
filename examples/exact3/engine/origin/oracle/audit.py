"""Replay kmutate's default sample for each implementation using the committed oracle."""
from pathlib import Path
import csv, os, subprocess, sys

def audit(directory, regenerate=True):
    directory.mkdir(exist_ok=True,parents=True)
    modules=sorted(p.stem for p in Path('.').glob('*.lsrk') if p.stem!='types')
    rows=[]
    for module in modules:
        report=directory/(module+'.tsv')
        if regenerate:
            report.unlink(missing_ok=True)
            result=subprocess.run(['kmutate',module+'.lsrk','--root','.',
                '--run','python3 oracle/fault.py '+module,'--out',report])
            if result.returncode not in (0,1): result.check_returncode()
        with report.open() as f:
            faults=list(csv.DictReader(f,delimiter='\t'))
        assert faults and all(f['file']==module+'.lsrk' for f in faults),module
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
