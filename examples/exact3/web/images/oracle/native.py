import os,json,subprocess,sys
from pathlib import Path

def compare(mode,run,work,stage,funcs):
    src=work/'native.rs'
    src.write_text(funcs+''.join(Path('oracle',s+'.rs').read_text() for s in ('compare','adapter/decode','wide')))
    exe=work/'compare'
    run('rustc','--edition=2021','-O',src,'-L',work,'-lstatic=webimages','-o',exe,
        env=dict(os.environ,BINDINGS=str(work/'webimages.rs'),HEADERS=str(Path('oracle/headers.tsv').resolve())))
    if mode=='bench':
        samples=[]
        checks=set()
        for i in range(5):
            pair={}
            for arm in (['rust','k'] if i%2==0 else ['k','rust']):
                code='import resource,subprocess,sys;subprocess.run(sys.argv[1:],check=True);print(resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)'
                ns,checksum,count,rss=map(int,run(sys.executable,'-c',code,exe,arm).split())
                checks.add((checksum,count))
                pair[arm]=dict(ns=ns,maxrss=rss,checksum=checksum,count=count)
            assert len(checks)==1
            samples.append(pair)
            print(pair,flush=True)
        Path('baseline.json').write_text(json.dumps(dict(workload='headers',platform=sys.platform,samples=samples),indent=2)+'\n')
        return
    stage['wide_headers']=int(run(exe,'wide'))
    assert stage['wide_headers']>0
    good,bad,panics=map(int,run(exe,'generate').split())
    assert good and bad and good+bad+panics>=1000000
    stage['generated']=dict(accepted=good,absent=bad,panics=panics)
    stage['wasm']=int(run('node','oracle/wasm.mjs',work/'webimages.wasm'))
    assert stage['wasm']==stage['headers']['vectors']
