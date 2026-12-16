from pathlib import Path
import json, shutil, subprocess, sys

def bench(rust, work, run, pins):
    tabs = (rust/'engine/core-plan/src/tabs.rs').read_text()
    def part(start,end):
        return tabs[tabs.index(start):tabs.index(end,tabs.index(start))]
    selector = (part('const ROLE:', '/// A node no region')+
                part('#[derive(Default)]\nstruct Entry','    #[inline]\n    fn read(')+
                '}\nstruct Tree(Vec<Entry>);\nimpl Tree {\n'+
                part('    fn root_of(', '/// The boot passes'))
    (work/'selector.rs').write_text(selector)
    vectors=json.loads(Path('oracle/vectors.json').read_text())['open']
    (work/'inputs.rs').write_text('&['+','.join(f'(&{a},&{b})' for a,b in vectors)+']')
    shutil.copy('oracle/bench.rs',work)
    run(2,'rustc','--edition=2021','-O','bench.rs','-L','abi','-lstatic=tabs')
    pairs=[]
    for i in range(5):
        pair={}
        for arm in (['rust','k'] if i%2==0 else ['k','rust']):
            child='import resource,subprocess; print(subprocess.check_output(["./bench","'+arm+'"],text=True).strip(),resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)'
            ns,count,checksum,rss=map(int,subprocess.check_output([sys.executable,'-c',child],cwd=work).split())
            pair[arm]=dict(ns=ns,calls=count,sites=checksum,ru_maxrss=rss)
        for key in ['calls','sites']: assert pair['k'][key]==pair['rust'][key]
        pairs.append(pair)
        print(pair,flush=True)
    Path('baseline.json').write_text(json.dumps(dict(pins,workload='ordered opening',pairs=pairs),indent=2)+'\n')
