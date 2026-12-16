"""Build one independent Rust-answer substitution per writer and name lookup."""
import re
from pathlib import Path

def string(text):
    return 'r#####"'+text+'"#####'

def record(row):
    op,flags,id,s,x,m,result=row
    expected=next(iter(result.values()))
    s,x,answer=map(string,(s,x,expected))
    err=str('Err' in result).lower()
    return f'({op},{flags},{id},{s},{x},&{m},{err},{answer}),'

def operations():
    ops=[]
    for line in Path('api.lsrk').read_text().splitlines():
        bounds=re.search(r'if (?:op>=(\d+) and )?op<=(\d+): result=',line)
        if bounds: ops.extend(range(int(bounds[1] or 0),int(bounds[2])+1))
    assert ops and len(set(ops))==len(ops)
    return ops

def bridge_code():
    adapter=Path('oracle/adapter')
    bridge=(adapter/'bridge.rs').read_text()+(adapter/'parts.rs').read_text()
    bridge=bridge.replace('pub(crate) extern crate viewport_abi as k;', 'mod k {include!("viewport.rs");}')
    return bridge.replace(', oracle:impl FnOnce()->Result<String,String>','').replace('&[],oracle)','&[])')

def native(work,run,rows):
    entries=operations()
    cases=[min((r for r in rows if r[0]==op and next(iter(r[-1].values()))),key=lambda r:len(str(r)))
           for op in entries]
    wide=[r for r in rows if 8<=r[0]<=14]
    bridge=bridge_code()
    assert bridge.count('bytes.truncate(n as usize);')==bridge.count('    answer\n}')==1
    bridge=bridge.replace('bytes.truncate(n as usize);','bytes.truncate(n as usize); if marked(op){bytes.push(33);}')
    bridge=bridge.replace('    answer\n}', '''    if REPLACE && marked(op) {
        let c=CASES.iter().find(|v|v.0==op).unwrap();
        if c.6 {Err(c.7.into())} else {Ok(c.7.into())}
    } else {answer}
}''')
    target='k::web_viewport_field(name[..end].as_bytes()).unwrap()'
    assert bridge.count(target)==1
    bridge=bridge.replace(target,'let n='+target+'; if marked(NAME) {if REPLACE {0}else{n+1}}else{n}')
    fixture='\nconst NAME:u32=u32::MAX;\nfn marked(op:u32)->bool{MARK==Some(op)}\n'
    for key,data in [('CASES',cases),('WIDE',wide)]:
        fixture+=f'const {key}:&[(u32,u32,u32,&str,&str,&[u32],bool,&str)]=&[\n'+ '\n'.join(map(record,data))+'\n];\n'
    src=work/'bypass.rs'
    exe=work/'bypass'
    body=bridge+fixture+Path('oracle/adapter/bypass.rs').read_text()
    def build(binary,mark='None',replace='false'):
        src.write_text(f'const MARK:Option<u32>={mark};const REPLACE:bool={replace};\n'+body)
        run('rustc','--edition=2021',src,'-L',work,'-lstatic=viewport','-o',binary)
    build(exe)
    count,parts,capacities,segmented=map(int,run(exe).split())
    assert count==len(entries)+1 and parts==len(wide)
    changes=[]
    for op in entries+[2**32-1]:
        message='name result lost' if op==2**32-1 else 'writer result lost '+str(op)
        run(exe,str(op),reject=message)
        mutant=work/'substitute'
        build(mutant,f'Some({op})')
        run(mutant)
        build(mutant,f'Some({op})','true')
        run(mutant,reject=message)
        changes.append('field' if op==2**32-1 else op)
    src.write_text('const MARK:Option<u32>=None;const REPLACE:bool=false;\n'+body)
    return dict(checked=count,early_success_refused=len(changes),rust_answer_refused=changes,segmented=parts,capacity_trials=capacities,capacity_fallbacks=segmented)
