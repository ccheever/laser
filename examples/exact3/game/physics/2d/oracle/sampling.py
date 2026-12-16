"""Run kmutate only when the exact comparison inputs lack an attested sample."""
import csv,hashlib,json,os,re,shutil,subprocess,sys,tempfile
from pathlib import Path
from join import join

LIMITS={'solver/row.lsrk':40,'solver/window.lsrk':22,'solver/pass.lsrk':12,
        'solver/sleep.lsrk':12,'solver/batch.lsrk':12,'solver/plan/arrange.lsrk':16}
FAST='python3 oracle/fast.py focused'
FULL='python3 oracle/fast.py audit'

def digest(data):
    return hashlib.sha256(data).hexdigest()

def canonical(data):
    return digest(json.dumps(data,separators=(',',':'),sort_keys=True).encode())

def inputs():
    def hashes(paths):
        return {str(p):digest(p.read_bytes()) for p in sorted(paths) if p.is_file()}
    k=hashes([*Path('.').glob('*.lsrk'),*(p for d in ('body','ccd','solver') for p in Path(d).rglob('*.lsrk'))])
    files=[f for f in k if Path(f).name not in ('types.lsrk','fields.lsrk')]
    context=dict(compiler=os.environ['K_PIN'],files=k,joined_sha256=digest(join(plan=True,admit=True).encode()),
        vectors=hashes(Path('oracle')/f for f in ('vectors.jsonl','minimum.jsonl','transport.jsonl')),
        scripts=hashes(Path('oracle')/f for f in ('sample.sh','sampling.py','fast.py','join.py','minimum.py','replay.py','audit.py')),
        vendor=hashes(Path('vendor').rglob('*')),seed=1,fast=FAST,run=FULL)
    key=canonical(context)
    return context,{f:dict(file_sha256=k[f],inputs_sha256=key,limit=LIMITS.get(f,4)) for f in files}

def valid(record,key):
    if not record or record.get('inputs')!=key:return False
    trials=record['trials']
    return (len(trials)<=key['limit'] and record['trials_sha256']==canonical(trials)
            and all(row[-1] in ('refused','SURVIVED') for row in trials))

def available(folder,keys):
    saved={}
    if Path('evidence.json').exists():
        old=json.loads(Path('evidence.json').read_text()).get('kmutate',{})
        if old.get('input_manifest'):
            by_file={f:[] for f in keys}
            for row in old['trials']:
                if row[0] in keys:by_file[row[0]].append(row)
            for f,record in old['records'].items():
                if f in keys and canonical(old['input_manifest'])==keys[f]['inputs_sha256']:
                    saved[f]=dict(record,trials=by_file[f])
    for f,key in keys.items():
        p=folder/(f.replace('/','_')+'.json')
        if p.exists():
            obj=json.loads(p.read_text())
            if valid(obj,key):saved[f]=obj
    return {f:r for f,r in saved.items() if valid(r,keys[f])}

def samples(folder):
    context,keys=inputs()
    records=available(folder,keys)
    assert records.keys()==keys.keys(),('Missing or stale mutation samples',sorted(keys.keys()-records.keys()))
    trials=[]
    for f in keys:
        rows=records[f].pop('trials')
        assert all(t[0]==f for t in rows)
        trials.extend(rows)
    survivors=[t[:4] for t in trials if t[-1]=='SURVIVED']
    return dict(command='./oracle/sample.sh',files=len(keys),compiler_by_file={f:context['compiler'] for f in keys},
        input_manifest=context,records=records,seed=1,max_per_file=4,exceptions=LIMITS,
        rejected=len(trials)-len(survivors),total=len(trials),survivors=survivors,trials=trials)

def main(requested):
    from snapshot import snapshots,game_snapshot
    snapshots()
    game_snapshot()
    folder=Path(os.environ.get('P2_SCRATCH',str(Path(os.environ['CARGO_TARGET_DIR'])/'planar'))).resolve()/'samples'
    folder.mkdir(parents=True,exist_ok=True)
    context,keys=inputs()
    previous=available(folder,keys)
    assert not set(requested)-keys.keys(),sorted(set(requested)-keys.keys())
    jobs=int(os.environ.get('P2_JOBS','2'))
    assert 1<=jobs<=2
    with tempfile.TemporaryDirectory(dir=folder) as tmp:
        src=Path(tmp)/'sources'
        src.mkdir()
        for file in context['files']:
            dst=src/file
            dst.parent.mkdir(parents=True,exist_ok=True)
            shutil.copyfile(file,dst)
        for name in ('oracle','vendor'):(src/name).symlink_to(Path(name).resolve(),target_is_directory=True)
        for f in requested or sorted(keys,key=lambda f:f!='hull.lsrk'):
            if f in previous:
                print('Verified cached sample',f,flush=True)
                continue
            print('Sampling',f,flush=True)
            out=folder/(f.replace('/','_')+'.tsv')
            if out.exists():out.unlink()
            proc=subprocess.run(['kmutate',f,'--root','.','--fast',FAST,'--run',FULL,'--jobs',str(jobs),
                '--seed','1','--max',str(keys[f]['limit']),'--out',out],cwd=src,
                env=dict(os.environ,P2_FILE=f,TMPDIR=tmp))
            if proc.returncode not in (0,1) or not out.exists():raise SystemExit('Sweep failed for '+f)
            trials=[]
            lines=Path(f).read_text().splitlines()
            with out.open() as stream:
                for row in csv.DictReader(stream,delimiter='\t'):
                    i=int(row['line'])
                    assert row['file']==f and row['source'].strip()==lines[i-1].strip()
                    trials.append([f,i,row['was'],row['became'],row['result']])
            record=dict(inputs=keys[f],trials=trials,trials_sha256=canonical(trials),jobs=jobs)
            assert valid(record,keys[f]),('invalid result or timeout',f)
            assert proc.returncode==int(any(t[-1]=='SURVIVED' for t in trials))
            out.with_suffix('.json').write_text(json.dumps(record,indent=2)+'\n')
    assert inputs()[0]==context,'Mutation inputs changed during sampling'

if __name__=='__main__':main(sys.argv[1:])
