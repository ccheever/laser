"""Run launch units without touching the pinned Cargo tree."""
from pathlib import Path
import os,json,shutil,sys
sys.path[:0]=['launch/oracle','oracle','fix/oracle']
import run,subset,vectors,compare,web_options,publish,startup,entry_compare

def main():
    mode=sys.argv[1] if len(sys.argv)>1 else 'all'
    assert mode in ('all','k','sample','bench')
    w=run.work
    oracle=Path('launch/oracle').resolve()
    report=run.report
    print(w,flush=True)
    body,exports=subset.subset(w)
    entry=startup.replay()
    printing=publish.replay(oracle)
    web=web_options.replay(oracle)
    tests=vectors.replay(oracle)
    if mode!='sample':
        run.build(body)
        report['tests']=run.replay(body,tests+web+printing+entry)
        print(report['lean'],report['tests']['passed'],flush=True)
    # Run the actual assertions in Wasm too.
    import re
    tests+=web+printing+entry
    names=re.findall(r'^pub fn (test_xcli_\w+)\(\)',tests,re.M)
    wasm=tests.replace('pub fn test_xcli_', '@export_abi\npub fn test_xcli_')
    # Supply large diagnostic slabs from Wasm linear memory. Keep every
    # vector, comparison, return value and guest call identical.
    slab='edit t: Slice[u64],edit b: Slice[u8]'
    wasm=wasm.replace('want: Slice[u8],json: bool)', 'want: Slice[u8],json: bool,'+slab+')')
    wasm=re.sub(r'\tvar [tb]: FixedArray\[u(?:64,32768|8,131072)\]=fixed_new\(\)\n','',wasm)
    wasm=wasm.replace('edit t: t.as_mut_slice(),edit b: b.as_mut_slice()', 'edit t:,edit b:')
    wasm=re.sub(r'(test_xcli_publish_\d+)\(\)',r'\1('+slab+')',wasm)
    wasm=re.sub(r'(return xl_print\(.+?)\)\n',r'\1,edit t:,edit b:)\n',wasm)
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
        report['web_outputs']=publish.compare(run,oracle,w)
        report['startup']=entry_compare.compare(run,oracle,w,oracle/'adapter/entry.rs')
        assert report['startup']==103
        report['web_options']=web_options.compare(run,oracle,w)
        assert report['web_options']==100041 and (w/'web.bin').read_bytes()==(oracle/'web.bin').read_bytes()
    if mode=='bench':
        import launch_cost
        launch_cost.measure(w,oracle,report)
        launch_cost.startup(w,oracle,report)
    if mode=='all':
        report['mutations']=vectors.mutations(run,body,vectors.replay(oracle))+web_options.mutations(run,body,web)+publish.mutations(run,body,printing)+startup.mutations(run,body,entry)
        (oracle.parent/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    shutil.rmtree(w)

if __name__=='__main__':main()
