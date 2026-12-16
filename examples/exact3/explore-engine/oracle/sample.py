"""Replay committed vectors against a kmutate working copy."""
from pathlib import Path
import results, join, mutate, json, os, subprocess, sys, shutil, tempfile

tests = {
    'prepared': ['source_loans','audit_spans','audit_cursor','audit_config','audit_utf8','audit_toml','audit_restore','audit_error','decode_', 'exact_fit', 'policy_', 'document','cannot','config_'],
    'data': ['source_','catalogue_'],
    'bfs': ['bfs_0_1','bfs_1_1','bfs_2_1','bfs_2_2','bfs_4_1','bfs_4_2','bfs_7_1','bfs_5_2','frontier'],
    'host': ['audit_activity','audit_timer','delivery_order','directory','action_', 'reply_', 'slots_', 'bad_text', 'arm'],
    'fixture': ['audit_scalars','measure_bits','measure_runs','mount', 'controls_', 'controller','names'],
    'subject': ['locate_end','audit_key','audit_end','pending','bindings','queue','gate_','loans','dispatch','publication','bad_text'],
    'check': ['audit_wrap','report_', 'expect_', 'retention','controller'],
}
import hashlib, functools

LIMIT=40
def inputs():
    files=Path('oracle/order').read_text().splitlines()
    files+=['fields.lsrk','vendor/plan/values/num_writer.lsrk','vendor/kernel/style/position_try.lsrk']
    return files+['oracle/'+f for f in ('order','join.py','sample.py','mutate.py','results.py',
                        'private.lsrk','misuse.lsrk','edges.lsrk','vectors.txt','internal.txt','wasm.js')]

def digest(files):
    h=hashlib.sha256()
    for p in sorted(map(Path,files)):
        h.update(str(p).encode()+b'\0'+hashlib.sha256(p.read_bytes()).digest())
    return h.hexdigest()

@functools.lru_cache(maxsize=1)
def common():
    files=inputs()
    return dict(compiler_pin=os.environ['K_PIN'],
                compiler_sha256=hashlib.sha256(Path(shutil.which(os.environ['LASER'])).read_bytes()).hexdigest(),
                checker_sha256=hashlib.sha256(Path(shutil.which(os.environ['LASER_LEAN_CHECK'])).read_bytes()).hexdigest(),
                kmutate_sha256=hashlib.sha256(Path(shutil.which('kmutate')).read_bytes()).hexdigest(),
                vendor=digest(p for p in Path('vendor').rglob('*') if p.is_file()),
                scripts=digest(f for f in files if f.endswith(('.py','.js','/order'))),
                vectors=digest(f for f in files if f.startswith('oracle/') and f.endswith(('.lsrk','.txt'))),
                graph=digest(f for f in files if not f.startswith('oracle/')))

def signature(name):
    parts=dict(common(),source=digest([name+'.lsrk']),guards=hashlib.sha256(join.guards(name).encode()).hexdigest(),
               prefixes=tests[name])
    return dict(inputs=parts,sha256=hashlib.sha256(json.dumps(parts,sort_keys=True).encode()).hexdigest())

def graph(root,name):
    # Only the selected file's extra boundary tests are used in this sweep.
    for file in inputs()+[str(p) for p in Path('oracle/guards').glob(name+'.lsrk')]:
        dest=root/file
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(file,dest)
        assert dest.read_bytes()==Path(file).read_bytes()

def run():
    out=Path(os.environ['CARGO_TARGET_DIR'])/'ee_sessions'
    out.mkdir(parents=True,exist_ok=True)
    previous=json.loads(Path('evidence.json').read_text())['kmutate'].get('files',{})
    current={}
    failures=[]
    for name in sys.argv[2:] or tests:
        fp=signature(name)
        saved=previous.get(name,{})
        if len(sys.argv)==2 and all(saved.get(k)==v for k,v in fp.items()):
            current[name]=saved
            print(name,'retained',saved['compiler_pin'],flush=True)
            continue
        print(name,'sweeping',flush=True)
        cmd='python3 oracle/sample.py '+name
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp)
            graph(root,name)
            result=subprocess.run(['kmutate',root/(name+'.lsrk'),'--root',root,
                '--fast',cmd+' fast','--run',cmd+' whole','--jobs','2' if sys.argv[2:] else '1',
                '--max',str(LIMIT),'--seed','1','--out',out/(name+'.tsv')])
        if result.returncode not in (0,1) or not (out/(name+'.tsv')).exists():
            raise RuntimeError(name+' kmutate exit '+str(result.returncode))
        (out/(name+'.inputs')).write_text(json.dumps(fp))
        try:
            samples=results.classify(out/(name+'.tsv'),Path(name+'.lsrk'))
        except AssertionError as error:
            print(name,error,flush=True)
            failures.append(name)
            continue
        current[name]=dict(**fp,compiler_pin=os.environ['K_PIN'],samples=samples)
        (out/'samples.json').write_text(json.dumps(current))
    if failures:
        raise RuntimeError('review survivors: '+str(failures))

def replay(name,fast):
    assert os.environ['KMUTATE_ROOT']
    raw=join.source()
    cases=join.cases()
    path=Path('selected.lsrk')
    if fast:
        path.write_text(mutate.select(raw,cases,['seed_'+name,*tests[name]]))
    else:
        path.write_text(raw+'\n'+cases)
    count=path.read_text().count('pub fn test_')
    assert count>0
    result=subprocess.run([os.environ['LASER'],'build',path,'--target=wasm32','--dev','--lean',
                           '--wasm-ld-arg','-zstack-size=4194304','-o','trial.wasm'])
    if result.returncode: sys.exit(result.returncode)
    result=subprocess.run(['node','oracle/wasm.js','trial.wasm'],stdout=subprocess.PIPE,timeout=60)
    if result.returncode: sys.exit(result.returncode)
    assert int(result.stdout)==count

if __name__=='__main__':
    if sys.argv[1]=='run':
        run()
    else:
        replay(sys.argv[1],sys.argv[2]=='fast')
