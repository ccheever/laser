"""Independent staging experiment for the lead's missing JSON imports."""
import json,os,sys,subprocess,tempfile
from pathlib import Path

sys.path.insert(0,str(Path('oracle').resolve()))
from graph import joined,run

with tempfile.TemporaryDirectory() as temp:
    d=Path(temp)
    joined.stage(d,{})
    hooks={}
    changes=[]
    for row in joined.inventory():
        group=row['group']
        sources=joined.sources(group)
        if not sources: continue
        hooks[group]=joined.group_source(d,group,sources)
        if group in ('trace','replay'):
            # Process already includes these source files in its order.
            f=d/(group+'.lsrk')
            s=f.read_text()
            for key in ['json','radix','pull','ignore']:
                header='from "'+key+'.lsrk" import '
                if header not in s: continue
                p=Path('vendor/base',key+'.lsrk')
                assert (group/p).read_bytes()==('process'/p).read_bytes()
                changes.append([group,key])
                s=s.replace(header,'from "process.lsrk" import ')
            f.write_text(s)
    proof=dict(groups=list(hooks),routed_to_process=changes,**joined.probe(d,hooks))
    for name,extra in [('native',['--static-lib','joined.a']),('wasm',['--target=wasm32','-o','loop.wasm'])]:
        args=['build','combined.lsrk','--release','--lean',*extra]
        r=run(d,args)
        assert r['verification_mode']=='lean4'
        proof[name]=dict(command='laser '+' '.join(args),approved=r['lean_approved'],residual=r['lean_total']-r['lean_approved'])
    r=run(d,['test','combined.lsrk','--native-timeout-ms','3600000'])
    assert r['passed'] and len(r['arms'])==3 and not r['entry_errors']
    assert [e['status'] for e in r['entries']]==['complete']
    proof['three_arm']=r['passed']
    subprocess.run(['node','oracle/records.js',d/'loop.wasm'],check=True,stdout=sys.stderr)
    print(json.dumps(proof,indent=2))
