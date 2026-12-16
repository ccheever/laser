"""Build one isolated mutation at a time against the committed oracle."""
from pathlib import Path
import csv,hashlib,json,os,shutil,subprocess,sys
from wasm import flags

def audit(work,modules):
    root=work/'audit'
    root.mkdir(exist_ok=True)
    for f in [*Path('.').glob('*.lsrk'),Path('../shared.lsrk'),*Path('oracle').glob('*.tsv'),
              *[Path('oracle')/x for x in ('join.py','wasm.py','audit.py','wasm.js')]]:
        shutil.copy(f,root)
    shutil.copytree('vendor',root/'vendor',dirs_exist_ok=True)
    counts={}
    for module in modules:
        out=work/(module+'-audit.tsv')
        command='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; exec python3 audit.py trial'
        args=['kmutate',module+'.lsrk','--root','.', '--max','20','--seed','1','--jobs','1','--timeout','120','--out',str(out),'--run',command]
        print(*args,flush=True)
        result=subprocess.run(args,cwd=root,env=dict(os.environ,TMPDIR=str(work)))
        if not out.exists() or result.returncode not in [0,1]:raise RuntimeError(module)
        with out.open() as f:rows=list(csv.DictReader(f,delimiter='\t'))
        assert rows and all(r['result'] in ('refused','SURVIVED') for r in rows)
        counts[module]=rows
    return counts

if __name__=='__main__':
    if sys.argv[1]=='trial':
        from join import join
        src=join(Path('.'))
        subprocess.run(flags(src),check=True)
        subprocess.run(['node','wasm.js'],check=True)
    else:
        audit(Path(os.environ['CARGO_TARGET_DIR'])/'cli-projection',sys.argv[1:])

def verify(work):
    # Update 7 keeps the original sweep for unchanged writer vectors.
    previous=json.loads(Path('oracle/writer-sweep.json').read_text())
    for path,digest in previous['sha256'].items():
        assert hashlib.sha256(Path(path).read_bytes()).hexdigest()==digest,path
    modules=sorted({f.stem for f in Path('.').glob('*.lsrk')}-set(previous['refused']))
    import faults
    targeted=faults.verify(work)
    results=audit(work,modules)
    def key(r):return tuple(r[k] for k in ('file','line','was','became'))
    with Path('mutation-survivors.tsv').open() as f:
        allowed={key(r) for r in csv.DictReader(f,delimiter='\t') if r['reason']}
    survivors={key(r) for rows in results.values() for r in rows if r['result']=='SURVIVED'}
    survivors.update(map(tuple,previous['equivalent']))
    assert survivors==allowed,(survivors,allowed)
    assert all(len(rows)==20 for rows in results.values())
    return dict(compiler_pin=os.environ['K_PIN'],carried=previous,audit_faults=targeted,
                command='python3 oracle/audit.py '+' '.join(modules),seed=1,
                tried=sum(map(len,results.values())),equivalent=sorted(survivors),
                refused={k:sum(r['result']=='refused' for r in v) for k,v in results.items()})
