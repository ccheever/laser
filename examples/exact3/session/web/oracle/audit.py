"""Reuse verified samples only for the exact inputs and compiler that produced them."""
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

CACHE=Path('oracle/sweep-cache.json')

def stamp(data):
    return hashlib.sha256(json.dumps(data,sort_keys=True,separators=(',',':')).encode()).hexdigest()

def inputs():
    from inputs import replay, extra_tests, port_tests
    vectors=Path('oracle/vectors.jsonl').read_text()
    files=list(Path('.').glob('*.lsrk'))
    for root in ['vendor','generated','repro','oracle']:
        files.extend(Path(root).rglob('*.lsrk'))
    files.extend(f for f in Path('vendor').rglob('*') if f.is_file())
    files.extend(Path('oracle')/f for f in ('mutant.py','audit.py','inputs.py','deps.py',
                                             'replay.py','wasm.mjs','vectors.jsonl'))
    hashes={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(files)}
    hashes['rendered_tests']=hashlib.sha256((replay(vectors)+extra_tests()+port_tests()).encode()).hexdigest()
    return dict(compiler_pin=os.environ['K_PIN'],sha256=hashes)

def audit(run=None):
    manifest=inputs()
    signature=stamp(manifest)
    prior={}
    if CACHE.exists():
        saved=json.loads(CACHE.read_text())
        if saved['inputs']==manifest:
            prior=saved['samples']
    carried={}
    result={}
    allowed=reasons()
    seen=set()
    work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'session-web'
    work.mkdir(parents=True,exist_ok=True)
    for src in sorted(Path('.').glob('*.lsrk'),key=lambda p:(p.name!='change.lsrk',p.name)):
        digest=hashlib.sha256(src.read_bytes()).hexdigest()
        if src.name in prior:
            row=prior[src.name]
            assert row['inputs_sha256']==signature and row['compiler_pin']==manifest['compiler_pin']
            assert row['sha256']==digest and row['sampled']==40
            assert len(row['survivors'])==row['survived']==40-row['refused']
            assert row['receipt']==stamp({k:v for k,v in row.items() if k!='receipt'})
            carried[src.name]=row
            seen.update(map(tuple,row['survivors']))
            continue
        log=work/src.with_suffix('.tsv')
        log.unlink(missing_ok=True)
        invalidated=work/'invalidated'
        invalidated.unlink(missing_ok=True)
        cmd=['kmutate',src,'--root','.','--jobs','2','--max','40','--seed','1',
             '--fast',f'python3 -B oracle/mutant.py {src.name}',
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
                              survived=len(survivors),survivors=survivors,inputs_sha256=signature)
        result[src.name]['receipt']=stamp(result[src.name])
        # Preserve finished samples across an interrupted sweep.
        assert inputs()==manifest
        CACHE.write_text(json.dumps(dict(inputs=manifest,samples={**prior,**result}),indent=2,sort_keys=True)+'\n')
    assert seen|set(EQUIVALENT)==allowed,(seen,allowed)
    return dict(inputs_sha256=signature,carried_samples=carried,fresh_samples=result)

if __name__=='__main__':
    print(json.dumps(audit(),indent=2))
