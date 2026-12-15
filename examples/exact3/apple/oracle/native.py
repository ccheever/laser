"""Drive the persistent native owner, including create, destroy and slot reuse."""
import json, subprocess
from pathlib import Path
import join, replay

def check_owner(work,laser,data,run=None):
    def invoke(args):
        if run:
            return run(args,rung=2)
        subprocess.run(args,cwd=work,check=True)
    if not run:
        (work/'names.lsrk').write_text(join.names())
        invoke([laser,'build','names.lsrk','--owner','AppleNames','--release','--lean',
                '--emit-abi','namesabi','--static-lib','libnames.a'])
    lines=['#[allow(dead_code,unused_imports)] #[path="namesabi/names.rs"] mod names;',
           'fn main(){ let mut s=names::host::Session::new(1).unwrap();',
           's.create(0).unwrap(); assert!(s.empty(0).unwrap());']
    for case in map(json.loads,data.splitlines()):
        if case[0]!='turn': continue
        _,since,stamp,visits,progress,updates=case
        inc,epoch=since or (0,0)
        lines.append(f'assert_eq!(s.incarnation(0).unwrap(),{inc});')
        lines.append(f'assert_eq!(s.epoch(0).unwrap(),{epoch});')
        n=0
        assert len(visits)==len(progress)
        for (slot,node,name),after in zip(visits,progress):
            code=0 if n==after else 2 if updates[n][2] is None else 1
            lines.append(f'assert_eq!(s.visit(0,{slot},{node},{replay.octets(name)},false).unwrap(),{code});')
            n=after
        if stamp:
            call=f's.finish(0,{stamp[0]},{stamp[1]}).unwrap()'
            for slot,_,_ in updates[n:]:
                lines.append(f'assert_eq!({call},{slot+1});')
            lines.append(f'assert_eq!({call},0);')
    lines+=['assert!(s.empty(0).unwrap());','s.destroy(0).unwrap();',
            'assert!(s.empty(0).is_err()); s.create(0).unwrap();',
            'assert_eq!(s.incarnation(0).unwrap(),0); s.destroy(0).unwrap(); }']
    (work/'driver.rs').write_text('\n'.join(lines))
    invoke(['rustc','--edition=2021','driver.rs','-Lnative=.','-lstatic=names','-o','driver'])
    invoke([str(work/'driver')])
    return sum(s.count('assert') for s in lines)
