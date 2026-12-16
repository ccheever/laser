"""Run launch units without touching the pinned Cargo tree."""
from pathlib import Path
import os,json,shutil,sys
sys.path[:0]=['launch/oracle','oracle','fix/oracle']
import run,subset,vectors,compare

def main():
    mode=sys.argv[1] if len(sys.argv)>1 else 'all'
    assert mode in ('all','k','sample','bench')
    w=run.work
    oracle=Path('launch/oracle').resolve()
    report=run.report
    print(w,flush=True)
    body,exports=subset.subset(w)
    tests=vectors.replay(oracle)
    if mode!='sample':
        run.build(body)
        report['tests']=run.replay(body,tests)
        print(report['lean'],report['tests']['passed'],flush=True)
    # Run the actual assertions in Wasm too.
    import re
    names=re.findall(r'^pub fn (test_xcli_\w+)\(\)',tests,re.M)
    wasm=tests.replace('pub fn test_xcli_', '@export_abi\npub fn test_xcli_')
    (w/'manual.lsrk').write_text(body+'\n'+wasm+'\n')
    args=[a for name in exports+names for a in ('--wasm-export','laser_'+name)]
    build=json.loads(run.run(run.laser,'build','manual.lsrk','--target=wasm32','--lean','--release',*args,'--json'))
    assert build['ok'] and build['verification_mode']=='lean4'
    calls=int(run.run('node',oracle/'wasm.mjs',len(names)))
    report['wasm32']=dict(calls=calls,approved=build['lean_approved'],residual=build['lean_total']-build['lean_approved'])
    print(report['wasm32'],flush=True)
    if mode in ('all','bench'):
        report['rustc']=run.run('rustc','--version').strip()
        report['children']=compare.compare(run,oracle,w)
        print('Matched',report['children'],flush=True)
        assert report['children']==65
    if mode=='all':
        report['mutations']=vectors.mutations(run,body,tests)
        (oracle.parent/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    shutil.rmtree(w)

if __name__=='__main__':main()
