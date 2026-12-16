from pathlib import Path
import json, re

def compare(run,tree,work,names):
    prefix='#![allow(dead_code,unused_imports)]\n'
    prefix+=f'#[path="{work}/abi/unit.rs"] mod k_canvas;\n'
    entry=tree/'apple/examples/canvas_stress.rs'
    entry.write_text(prefix+'\n'.join(Path('oracle/'+name+'.rs').read_text() for name in names)+
                     '\nfn main(){\n'+'\n'.join('println!("'+n+' {}",'+n+'());' for n in names)+'\n}\n')
    stream=run(['cargo','rustc','--offline','--locked','-p','exact-apple-session','--features','canvas-draw',
                '--example','canvas_stress','--message-format=json-render-diagnostics','--',
                '-Copt-level=3','-Lnative='+str(work),'-lstatic=apple_canvas'],tree,log='stress-build.log')
    program=next(x['executable'] for x in map(json.loads,stream.splitlines()) if x.get('executable') and x['target']['name']=='canvas_stress')
    results={}
    for row in run([program],log='stress.log').splitlines():
        name,count=row.split()
        results[name]=int(count)
    assert set(results)==set(names) and min(results.values())>=1000000
    return results
