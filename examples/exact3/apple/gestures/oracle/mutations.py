"""Seed K faults in isolated copies using the committed Rust answers."""
import fcntl,hashlib,json,os,sys,subprocess,shutil
from pathlib import Path
d=Path(os.environ["TMPDIR"])
names=('bridge','queues','snapshot','reorder','payload','store')
# Preserve the four 24-row samples from the previous audit.
limit=40
def sample_limit(name):
    return limit if name in ('bridge','store') else 24

seed=43
inputs=['imports','join',*Path('join').read_text().splitlines(),'oracle/fault.py','oracle/wasm.py',
        'oracle/wasm.mjs','oracle/test.py','oracle/replay.py','oracle/vectors.txt',
        'oracle/queue.lsrk','oracle/boundary.lsrk']

def extra(name):
    return ['oracle/limits.py','oracle/limits.lsrk'] if name=='store' else []

def digest(data):
    return hashlib.sha256(data).hexdigest()

def boundaries(name):
    # The full replay uses the entire file. Seeded faults use the common
    # tests and the extra cases for the implementation being mutated.
    # Hash exactly the bytes staged for kmutate.
    marker=b"\n// Additional coverage for "
    common,*sections=Path("oracle/boundary.lsrk").read_bytes().split(marker)
    for section in sections:
        stem=section.splitlines()[0].decode().removesuffix(".lsrk")
        assert stem in names,stem
        if stem==name: common+=marker+section
    return common

def fingerprint(name):
    # A vector, driver, schema, import or test change invalidates all files.
    # A local implementation edit invalidates its own sweep. The joined
    # baseline still runs on all backends on every invocation of check.sh.
    shared=[p for p in inputs if p not in {n+'.lsrk' for n in names}]
    shared+=extra(name)
    hashes={p:digest(boundaries(name) if p=="oracle/boundary.lsrk" else Path(p).read_bytes()) for p in shared+[name+'.lsrk','../types.lsrk','../shared/hooks.lsrk','../shared/reorder.lsrk','../shared/queues.lsrk']}
    for path in sorted(Path('vendor').rglob('*')):
        if path.is_file(): hashes[str(path)]=digest(path.read_bytes())
    if name in ('bridge','store'): hashes['oracle/fast.py']=digest(Path('oracle/fast.py').read_bytes())
    return digest(json.dumps([hashes,seed,sample_limit(name),os.environ["K_PIN"]],sort_keys=True).encode())

def audit(files=names,force=False):
    with (d/"sweep.lock").open("a") as lock:
        fcntl.flock(lock,fcntl.LOCK_EX)
        sweep(files,force)

def sweep(files,force):
    audit=d/'faults'
    audit.mkdir(exist_ok=True)
    (audit/'vendor/motion/vendor/num').mkdir(exist_ok=True,parents=True)
    (audit/'oracle').mkdir(exist_ok=True)
    (audit/'shared').mkdir(exist_ok=True)
    # Only reuse a local sweep. A clean checkout has no such build output.
    cache=d.parent/'sweeps'
    cache.mkdir(exist_ok=True)
    metadata={}
    for name in files:
        key=fingerprint(name)
        prior=cache/(key+'.json')
        output=d/(name+'.tsv')
        record=Path('evidence.json')
        if not force and not prior.exists() and record.exists():
            data=json.loads(record.read_text()).get('rung2',{})
            prior_run=data.get('mutation_provenance',{}).get(name,{})
            if prior_run.get('inputs')==key:
                raw='\n'.join(data['mutations'][name])+'\n'
                assert prior_run['result']==digest(raw.encode()) and prior_run['pin']==os.environ['K_PIN']
                prior.write_text(json.dumps(dict(prior_run,tsv=raw)))
        if not force and prior.exists():
            saved=json.loads(prior.read_text())
            raw=saved.pop('tsv').encode()
            assert saved['inputs']==key and saved['result']==digest(raw) and saved['pin']==os.environ['K_PIN']
            print("Matching sweep",name,saved['pin'],flush=True)
            output.write_bytes(raw)
            metadata[name]=saved
            continue
        # Stage each copy just before measuring it. A sweep can span edits.
        for f in ['hooks','reorder','queues']:
            shutil.copyfile('../shared/'+f+'.lsrk',audit/'shared'/(f+'.lsrk'))
        for f in inputs+extra(name)+['oracle/fast.py']:
            shutil.copyfile(f,audit/f)
        (audit/"oracle/boundary.lsrk").write_bytes(boundaries(name))
        run='python3 -B oracle/limits.py --fault' if name=='store' else 'python3 -B oracle/fault.py'
        cmd=['kmutate',name+'.lsrk','--root','.', '--max',str(sample_limit(name)),'--seed',str(seed),
             '--jobs','2','--timeout','3600',
             '--out',str(output),'--fast','python3 -B oracle/fast.py '+name,'--run',run]
        print(cmd,flush=True)
        output.unlink(missing_ok=True)
        result=subprocess.run(cmd,cwd=audit,env=dict(os.environ,GESTURE_OUT=str(d)))
        if not output.exists(): raise RuntimeError(result)
        if fingerprint(name)!=key: raise RuntimeError("Inputs changed while testing "+name)
        metadata[name]=save(name,output,prior,key)
    if 'store' in metadata:
        cmd=[sys.executable,'-B','oracle/limits.py']
        limited=json.loads(subprocess.check_output(cmd,text=True))
        metadata['store']['bounded_owner']=dict(limited,command='python3 -B oracle/limits.py',pin=os.environ['K_PIN'])
    (d/'sweep.json').write_text(json.dumps(metadata,indent=2)+'\n')

def save(name,output,prior,key):
    limit=sample_limit(name)
    raw=output.read_bytes()
    lines=raw.decode().splitlines()[1:]
    meta=dict(inputs=key,result=digest(raw),pin=os.environ["K_PIN"],seed=seed,limit=limit)
    if len(lines)==limit and all(row.split('\t')[0]==name+'.lsrk' and
                                row.split('\t')[5]=='refused' for row in lines):
        prior.write_text(json.dumps(dict(meta,tsv=raw.decode())))
    return meta

if __name__=='__main__': audit(sys.argv[1:] or names,force=bool(sys.argv[1:]))
