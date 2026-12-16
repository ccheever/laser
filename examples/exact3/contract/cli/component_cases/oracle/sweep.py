"""Replay just the relevant fixed vectors in each disposable mutation copy."""
import hashlib,json,os,subprocess,sys
from pathlib import Path

groups={
    'growth': ['growth'],
    'lifetime': ['unpublished','a_fills','a_match','hiding'],
    'parity': ['mismatch','parity','style'],
    'alias': ['alias'],
    'dispatch': ['diagnostics','invalid','request','compile'],
}

def sweep(root,target):
    cache=root/'oracle/sweep.json'
    saved=json.loads(cache.read_text()) if cache.exists() else {}
    common=[root/'oracle/fast.py',root/'oracle/replay.py',
            root/'oracle/sweep.py',root/'oracle/trace.jsonl.gz',root/'oracle/control.lsrk',
            root/'oracle/growth.tsv',root.parent/'shared.lsrk',root.parent/'shared/compile_call.lsrk',
            root.parent/'shared/diagnostics.lsrk',*sorted((root/'vendor/base').glob('*.lsrk'))]
    env=dict(os.environ,COMPONENT_PARENT=str(root.parent),TMPDIR=str(target))
    results={}
    for name in groups:
        cmd=['kmutate',name+'.lsrk','--root','.','--max','40','--jobs','2','--seed','1191',
             '--run','python3 -B oracle/fast.py '+name,'--out',str(target/('mutate-'+name+'.tsv'))]
        h=hashlib.sha256(os.environ['K_PIN'].encode())
        for path in [*common,root/(name+'.lsrk')]: h.update(hashlib.sha256(path.read_bytes()).digest())
        if saved.get(name,{}).get('sha256')!=h.hexdigest():
            result=subprocess.run(cmd,cwd=root,env=env)
            rows=(target/('mutate-'+name+'.tsv')).read_text().splitlines()
            if result.returncode and not (result.returncode==1 and any('SURVIVED' in r for r in rows)): result.check_returncode()
            assert rows and not any('timeout' in r.lower() for r in rows)
            saved[name]=dict(sha256=h.hexdigest(),command=' '.join(cmd[:-2]),results=rows)
            cache.write_text(json.dumps(saved,indent=2)+'\n')
        rows=saved[name]['results']
        results[name]=dict(rows=len(rows)-1,survived=sum('SURVIVED' in line for line in rows))
        print(name,results[name])
    return results

if __name__=='__main__':
    sweep(Path.cwd(),Path(os.environ['CARGO_TARGET_DIR'])/'component')
