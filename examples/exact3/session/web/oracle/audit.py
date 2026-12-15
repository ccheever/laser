"""Refresh or check the per-file kmutate sample logs."""
import csv
import hashlib
from pathlib import Path
import subprocess

def audit(refresh=False):
    result={}
    with Path('mutation-survivors.tsv').open() as f:
        allowed={(r['file'],r['line'],r['was'],r['became']) for r in
                 csv.DictReader(f,delimiter='\t') if r['reason']}
    seen=set()
    for src in sorted(Path('.').glob('*.lsrk')):
        log=Path('oracle/audit')/src.with_suffix('.tsv')
        if refresh:
            log.unlink(missing_ok=True)
            subprocess.run(['kmutate',src,'--root','.','--run','python3 -B oracle/mutant.py','--out',log],check=False)
        lines=src.read_text().splitlines()
        with log.open() as f:
            rows=list(csv.DictReader(f,delimiter='\t',quoting=csv.QUOTE_NONE))
        assert len(rows)==40,src
        survivors=0
        for row in rows:
            assert row['file']==src.name,row
            if row['result']=='SURVIVED':
                key=(src.name,row['line'],row['was'],row['became'])
                assert key in allowed,row
                survivors+=1
                seen.add(key)
            else:
                assert row['result']=='refused',row
            assert lines[int(row['line'])-1].strip()==row['source'],row
        result[src.name]={'sha256':hashlib.sha256(src.read_bytes()).hexdigest(),'refused':len(rows)-survivors,'survived':survivors}
    assert seen==allowed
    return result

if __name__=='__main__':
    print(audit(True))
