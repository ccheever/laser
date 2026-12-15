"""Run each writer branch, then seed a skipped call independently."""
import os
from pathlib import Path

def string(text):
    return 'r#####"'+text+'"#####'

def native(work,run,rows):
    cases=[]
    for op in range(22):
        # A vacuous empty success would accept the seeded change.
        _,flags,id,s,x,m,result=min((r for r in rows if r[0]==op and next(iter(r[-1].values()))),
            key=lambda r:len(str(r)))
        expected=next(iter(result.values()))
        s,x,answer=map(string,(s,x,expected))
        err=str('Err' in result).lower()
        cases.append(f'({op},{flags},{id},{s},{x},&{m},{err},{answer}),')
    bridge=Path('oracle/adapter/bridge.rs').read_text()
    bridge=bridge.replace('pub(crate) extern crate viewport_abi as k;', 'mod k {include!("viewport.rs");}')
    bridge=bridge.replace(', oracle:impl FnOnce()->Result<String,String>','')
    src=work/'bypass.rs'
    src.write_text(bridge+'\nconst CASES:&[(u32,u32,u32,&str,&str,&[u32],bool,&str)]=&[\n'+
        '\n'.join(cases)+'\n];\n'+Path('oracle/adapter/bypass.rs').read_text())
    run('rustc','--edition=2021',src,'-L',work,'-lstatic=viewport','-o',work/'bypass')
    run(work/'bypass')
    for op in range(len(cases)):
        run(work/'bypass',str(op),reject=True)
    return dict(checked=len(cases),early_success_refused=len(cases))
