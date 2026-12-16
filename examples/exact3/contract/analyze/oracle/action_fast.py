"""Batch kmutate's deterministic edits. Select by the actual joined K digest."""
import hashlib,json,os,random,runpy,shutil,subprocess,sys,tempfile
from pathlib import Path
from join import join
from mutations import variants

def digest(body):
    return hashlib.sha256(body.encode()).hexdigest()

def build(d,src,edits):
    (d/'actions.lsrk').write_text(variants(src,edits) if edits else src)
    subprocess.run([os.environ['LASER'],'build','actions.lsrk','--lean','--target=wasm32',
                    '--wasm-export','laser_ca_run','-o','actions.wasm'],check=True,cwd=d)

def prepare(d,src):
    text=Path('actions.lsrk').read_text()
    faults=runpy.run_path(shutil.which('kmutate'))['faults'](text)
    group=[f for f in faults if f[0]==1]
    random.Random(1).shuffle(group)
    edits=[]
    ids={digest(src):0}
    for _,start,end,repl in group[:40]:
        edit=(text.expandtabs(2),(text[:start]+repl+text[end:]).expandtabs(2))
        edits.append(edit)
        ids[digest(src.replace(*edit,1))]=len(edits)
    assert len(ids)==41
    build(d,src,edits)
    (d/'actions.json').write_text(json.dumps(ids))

src=join()
batch=os.environ.get('CA_ACTION_BATCH')
if sys.argv[1:]==['prepare']:
    prepare(Path(batch),src)
else:
    with tempfile.TemporaryDirectory() as temp:
        d=Path(temp)
        if batch:
            module=Path(batch)/'actions.wasm'
            seed=json.loads((Path(batch)/'actions.json').read_text())[digest(src)]
        else:
            build(d,src,[])
            module=d/'actions.wasm'
            seed=0
        lines=(Path('oracle/vectors').read_text()+Path('oracle/cycles.vec').read_text()).splitlines()
        (d/'vectors').write_text(''.join(s+'\n' for s in lines if s.startswith(('17:','22:'))))
        command=['node','oracle/wasm.js',str(seed),module,d/'vectors']
        if batch:
            with (Path(batch)/f'mutant-{seed}.log').open('w') as log:
                try:
                    subprocess.run(command,check=True,timeout=12,stdout=log,stderr=log)
                except subprocess.TimeoutExpired:
                    log.write('timeout\n')
                    raise
        else:
            subprocess.run(command,check=True,timeout=12)
