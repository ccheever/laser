"""By default sweep every file. Carry only the pinned, unchanged pre-Update-7 sample on request."""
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

def prior_samples():
    path=os.environ.get('SW_PRIOR_SAMPLES')
    if not path: return {}
    from check import replay, extra_tests
    vectors=Path('oracle/vectors.jsonl').read_text()
    inputs=(vectors+replay(vectors)+extra_tests()).encode()
    # Pin the original vectors and generated test bodies as well as the
    # recorded ten samples. New modules have their own tests and no entry.
    assert hashlib.sha256(inputs).hexdigest()=='516325211743d1ed1f17ebc8a20c2a79904b7b8f9de22bbdfa15dce2a6254eb7'
    samples=json.loads(Path(path).read_text())['mutation_audit']['carried_samples']
    raw=json.dumps(samples,sort_keys=True).encode()
    assert hashlib.sha256(raw).hexdigest()=='c78d2edcc86b997f2ae352e83eadf2c1173fb286c5567d5e63ac0f8a7546c4f9'
    return samples

def audit(run=None):
    prior=prior_samples()
    carried={}
    result={}
    allowed=reasons()
    seen=set()
    work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'session-web'
    work.mkdir(parents=True,exist_ok=True)
    for src in sorted(Path('.').glob('*.lsrk')):
        digest=hashlib.sha256(src.read_bytes()).hexdigest()
        if prior.get(src.name,{}).get('sha256')==digest:
            carried[src.name]=prior[src.name]
            seen.update(map(tuple,prior[src.name]['survivors']))
            continue
        log=work/src.with_suffix('.tsv')
        log.unlink(missing_ok=True)
        invalidated=work/'invalidated'
        invalidated.unlink(missing_ok=True)
        cmd=['kmutate',src,'--root','.','--jobs','4','--max','40','--seed','1',
             '--run','python3 -B oracle/mutant.py','--out',log]
        print('Sampling',src,flush=True)
        if run is None:
            process=subprocess.run(cmd,capture_output=True,text=True)
        else:
            process=run(*cmd,fail=False)
        summary=process.stdout+process.stderr
        print(summary[-1000:],flush=True)
        assert not invalidated.exists(),'invalidated native test during sweep'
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
        result[src.name]=dict(sha256=digest,compiler_pin=os.environ["K_PIN"],
                              sampled=len(rows),refused=len(rows)-len(survivors),
                              survived=len(survivors),survivors=survivors)
    assert seen|set(EQUIVALENT)==allowed,(seen,allowed)
    return dict(carried_samples=carried,fresh_samples=result)

if __name__=='__main__':
    print(json.dumps(audit(),indent=2))
