from pathlib import Path
import json, re, shutil

def compare(run,tree,work,names):
    # Instrument a private test binding only. The Cargo adapters and
    # million-case replays still link the original two K archives.
    entries=[]
    def control(m):
        header,name,body=m.groups()
        entries.append(name)
        number=len(entries)
        return (header+f'\n    if crate::fault()=={number} {{return Ok(Default::default());}}'+body+
                f'    if crate::fault()==-{number} {{return Ok(Default::default());}}\n    Ok(out_ret)')
    binding=re.sub(r'(pub fn apple_canvas_(\w+)\([^\n]*\{)(.*?)    Ok\(out_ret\)',
                   control,(work/'abi/unit.rs').read_text(),flags=re.S)
    assert entries
    probe=tree/'apple/examples/probe'
    probe.mkdir(exist_ok=True)
    (probe/'unit.rs').write_text(binding)
    for f in ['measure.rs','commands.rs','admission.rs']:shutil.copy(Path('oracle/adapter')/f,probe/f)
    adapters=[]
    for f in ['measure.rs','commands.rs','admission.rs']:
        adapters+=re.findall(r'^pub(?:\(super\))? fn (\w+)(?:<[^>]*>)?\(', (probe/f).read_text(), re.M)
    target={'width':'finish','advance':'offer','validate':'validate','records':'records','lower':'lower','preflight':'preflight','surfaces':'surfaces'}
    assert sorted(adapters)==sorted(target)
    prefix='''#![allow(dead_code,unused_imports)]
#[path="probe/unit.rs"] mod k_canvas;
use std::sync::atomic::{AtomicI32,Ordering};
static FAULT:AtomicI32=AtomicI32::new(0);
fn fault()->i32{ FAULT.load(Ordering::Relaxed) }
'''
    original=(tree/'apple/canvas/session.rs').read_text()
    loop=original[original.index('        for canvas in plan'):original.index('        let core =')]
    # Observe the first rejected name before the product formats the error.
    loop,count=re.subn(r'return Err\(format!\("UIKit cannot present Canvas surface [^\n]+;', 'return Some(name);',loop)
    assert count==1
    entry=tree/'apple/examples/canvas_stress.rs'
    entry.write_text(prefix+Path('oracle/fallback.rs').read_text()+Path('oracle/entries.rs').read_text()+'\n'.join(Path('oracle/'+name+'.rs').read_text().replace('// ORIGINAL SURFACE LOOP',loop) for name in names)+
                     '''\nfn main(){
    if let Some(arg)=std::env::args().nth(1) {
        if arg=="fallback" {
            let mut args=std::env::args().skip(2);
            fallback(&args.next().unwrap(),args.next().unwrap().parse().unwrap(),args.next().is_some());
            return;
        }
        FAULT.store(arg.parse().unwrap(),Ordering::Relaxed);
        entry_checks();
        return;
    }
    entry_checks();
'''+ '\n'.join('println!("'+n+' {}",'+n+'());' for n in names)+'\n}\n')
    stream=run(['cargo','rustc','--offline','--locked','-p','exact-apple-session','--features','canvas-draw',
                '--example','canvas_stress','--message-format=json-render-diagnostics','--',
                '-Copt-level=3','-Lnative='+str(work),'-lstatic=apple_canvas'],tree,log='stress-build.log')
    program=next(x['executable'] for x in map(json.loads,stream.splitlines()) if x.get('executable') and x['target']['name']=='canvas_stress')
    results={}
    for row in run([program],log='stress.log').splitlines():
        name,count=row.split()
        results[name]=int(count)
    assert set(results)==set(names) and min(results.values())>=1000000
    for i,name in enumerate(entries,1):
        for code in [i,-i]:
            run([program,str(code)],fail=True)
    for name in adapters:
        cmd=[program,'fallback',name,str(entries.index(target[name])+1)]
        run(cmd)
        run(cmd+['swap'],fail=True)
    return results,dict(stock_substitutions=adapters,stock_refused=len(adapters),entries=entries,skipped=len(entries),replaced=len(entries))
