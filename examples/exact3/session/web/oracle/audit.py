"""Run a fresh three-arm sample for each implementation, never consume a previous run."""
import csv
import hashlib
import json
import os
from pathlib import Path
import subprocess

# Independent reviewer changes that behave identically for every input.
EQUIVALENT = [
    ('lookup.lsrk', '24', 'count==64', 'count>=64'),
    ('build.lsrk', '27', '0-as_i32', '0-%as_i32'),
]

def reasons():
    with Path('mutation-survivors.tsv').open() as f:
        return {(r['file'],r['line'],r['was'],r['became']) for r in
                csv.DictReader(f,delimiter='\t') if r['reason'].strip()}

def audit(run=None):
    result={}
    allowed=reasons()
    seen=set()
    work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'session-web'
    work.mkdir(parents=True,exist_ok=True)
    for src in sorted(Path('.').glob('*.lsrk')):
        log=work/src.with_suffix('.tsv')
        log.unlink(missing_ok=True)
        cmd=['kmutate',src,'--root','.','--jobs','4','--max','40','--seed','1',
             '--run','python3 -B oracle/mutant.py','--out',log]
        print('Sampling',src,flush=True)
        if run is None:
            process=subprocess.run(cmd,capture_output=True,text=True)
        else:
            process=run(*cmd,fail=False)
        summary=process.stdout+process.stderr
        print(summary[-1000:],flush=True)
        assert log.is_file(),summary
        with log.open() as f:
            rows=list(csv.DictReader(f,delimiter='\t',quoting=csv.QUOTE_NONE))
        assert len(rows)==40,(src,len(rows),summary)
        lines=src.read_text().splitlines()
        survivors=[]
        for row in rows:
            assert row['file']==src.name,row
            if row['result']=='SURVIVED':
                key=(src.name,row['line'],row['was'],row['became'])
                assert key in allowed,row
                survivors.append(key)
                seen.add(key)
            else:
                assert row['result']=='refused',row
            assert lines[int(row['line'])-1].strip()==row['source'],row
        assert process.returncode==0 or (process.returncode==1 and survivors),summary
        result[src.name]=dict(sha256=hashlib.sha256(src.read_bytes()).hexdigest(),
                              sampled=len(rows),refused=len(rows)-len(survivors),
                              survived=len(survivors),survivors=survivors)
    assert seen|set(EQUIVALENT)==allowed,(seen,allowed)
    return result

if __name__=='__main__':
    print(json.dumps(audit(),indent=2))
