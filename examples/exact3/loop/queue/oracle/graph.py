"""Exercise the lead's source order independently of ledger validation."""
from check import os, Path, root, work, run, laser, shutil, sys, json

def graph():
    loop=root.parent
    sys.path.insert(0,str(loop/'oracle'))
    dest=work/'graph'
    dest.mkdir(exist_ok=True)
    os.chdir(loop)
    try:
        import joined
        shutil.copy('types.lsrk',dest)
        for p in Path('shared').glob('*.lsrk'):
            if not p.stem.endswith('_test'): shutil.copy(p,dest)
        shutil.copy('process/vendor/base/digest.lsrk',dest)
        for name in ['fields','text','number']:shutil.copy('vendor/base/'+name+'.lsrk',dest)
        joined.base_module(dest)
        hooks={}
        for row in joined.inventory():
            group=row['group']
            files=joined.sources(group)
            if files: hooks[group]=joined.group_source(dest,group,files)
        report=joined.probe(dest,hooks)
    finally:
        os.chdir(root)
    assert 'queue' in hooks
    report['groups']=list(hooks)
    for key,flags in [('native',['--static-lib','libloop.a']),('wasm32',['--target=wasm32','-o','loop.wasm'])]:
        r=json.loads(run([laser,'build','combined.lsrk','--release','--lean','--json',*flags],dest))
        assert r['ok'] and r['verification_mode']=='lean4'
        report[key]=dict(approved=r['lean_approved'], residual=r['lean_total']-r['lean_approved'])
    result=json.loads(run([laser,'test','combined.lsrk','--json'],dest))
    assert result['ok'] and result['passed'] and len(result['arms'])==3
    assert result['entry_errors']==result['failed']==0
    assert [e['status'] for e in result['entries']]==['complete']
    report['test']=dict(passed=result['passed'],arms=result['arms'])
    run(['node','../oracle/records.js',dest/'loop.wasm'])
    report['records_wasm']=True
    report['queue_wasm']=int(run(['node','oracle/wasm.js',dest/'loop.wasm']))
    return report

if __name__=='__main__':print(graph())
