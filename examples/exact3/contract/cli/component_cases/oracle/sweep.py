"""Verify saved sweeps. Only an explicit refresh can launch kmutate."""
import hashlib,json,os,subprocess,sys
from pathlib import Path
from fast import groups,focused

def fingerprint(root,name):
    paths=[root/(name+'.lsrk'),root/'oracle/fast.py',root/'oracle/replay.py',
           root/'oracle/sweep.py',root/'oracle/trace.jsonl.gz',root/'oracle/control.lsrk',
           root/'oracle/growth.tsv',root.parent/'shared.lsrk',root.parent/'shared/compile_call.lsrk',
           root.parent/'shared/diagnostics.lsrk',*sorted((root/'vendor/base').glob('*.lsrk'))]
    hashes={os.path.relpath(path,root):hashlib.sha256(path.read_bytes()).hexdigest() for path in paths}
    hashes['joined_test']=hashlib.sha256(focused(root,name).encode()).hexdigest()
    return dict(pin=os.environ['K_PIN'],inputs=hashes)

def sweep(root,target,refresh=()):
    saved=json.loads((root/'oracle/sweep.json').read_text())
    dest=target/'sweep.json'
    if refresh and dest.exists():
        scratch=json.loads(dest.read_text())
        for name in groups:
            if scratch.get(name,{}).get('identity')==fingerprint(root,name):
                saved[name]=scratch[name]
    env=dict(os.environ,COMPONENT_PARENT=str(root.parent),TMPDIR=str(target))
    results={}
    for name in groups:
        identity=fingerprint(root,name)
        entry=saved.get(name,{})
        if entry.get('identity')!=identity:
            if name not in refresh:
                if refresh: continue
                raise RuntimeError('stale sweep for '+name+'; refresh the changed file explicitly')
            cmd=['kmutate',name+'.lsrk','--root','.','--max','40','--jobs','2','--seed','1191',
                 '--fast','python3 -B oracle/fast.py '+name,'--run','python3 -B oracle/fast.py all']
            raw=target/('mutate-'+name+'.tsv')
            result=subprocess.run(cmd+['--out',str(raw)],cwd=root,env=env)
            rows=raw.read_text().splitlines()
            if result.returncode and not (result.returncode==1 and any('SURVIVED' in r for r in rows)):
                result.check_returncode()
            assert len(rows)>1 and not any('timeout' in r.lower() for r in rows)
            saved[name]=dict(identity=identity,command=cmd,results=rows)
            dest.write_text(json.dumps(saved,indent=2)+'\n')
        rows=saved[name]['results']
        assert 1<len(rows)<=41
        results[name]=dict(rows=len(rows)-1,survived=sum('SURVIVED' in line for line in rows),pin=identity['pin'])
        print(name,results[name],flush=True)
    return results

if __name__=='__main__':
    names=sys.argv[1:]
    assert names and all(name in groups for name in names)
    dest=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'component'
    dest.mkdir(parents=True,exist_ok=True)
    sweep(Path.cwd(),dest,names)
