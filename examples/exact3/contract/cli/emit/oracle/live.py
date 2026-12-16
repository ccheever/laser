"""An extra build after each suite observes returns from the generated FFI."""
from pathlib import Path
import os, re, subprocess
from adapter.install import config

STOCK = '''
macro_rules! compare { ($entry:literal,$expr:expr) => {{
    std::fs::write(dir.join(count.to_string()),format!("{:?}",$expr)).unwrap();
    count+=1;
}};}
'''
ADAPTER = '''
macro_rules! compare { ($entry:literal,$expr:expr) => {{
    let want=std::fs::read_to_string(dir.join(count.to_string())).unwrap();
    #[allow(unused_mut)] let mut attempt=|skip:bool| {
        cli_k::clear_calls();
        let value=if skip {want.clone()} else {format!("{:?}",$expr)};
        if !skip {assert_eq!(value,want,"call {} {}",count,$entry);}
        let matches=|answer:&str|answer==want && $entry.split('+').all(cli_k::called);
        if !skip {assert!(!matches(&(value.clone()+"!")),"accepted replacement {}",$entry);}
        matches(&value)
    };
    assert!(!attempt(true),"accepted bypass {}",$entry);
    assert!(attempt(false),"missed call {} {}",count,$entry);
    count+=1;
}};}
'''
TRACE = '''
thread_local! {static CALLS:std::cell::RefCell<Vec<&'static str>>=std::cell::RefCell::new(Vec::new());}
pub fn clear_calls(){CALLS.with(|v|v.borrow_mut().clear());}
pub fn called(name:&str)->bool{CALLS.with(|v|v.borrow().contains(&name))}
'''
def live(work,tree,group):
    adapted=group=='adapter'
    entry=tree/'contract/cli/src/lib.rs'
    src=entry.read_text()
    symbols=entry.parent/'symbols.rs'
    owner=entry.parent/'symbols/types.rs'
    symbols_src=symbols.read_text()
    owner_src=owner.read_text()
    root=work/'live'
    root.mkdir(exist_ok=True)
    for f in ('app.forma','app.contract'):
        (root/f).unlink(missing_ok=True)
    if adapted:
        bindings=(work/'abi/emit.rs').read_text()
        def hit(m):
            return m[0]+'\n    crate::CALLS.with(|v|v.borrow_mut().push("'+m[1]+'"));'
        bindings=re.sub(r'pub fn (cli_\w+)\(.*?LaserError::from_status\(st\)\?;',hit,bindings,flags=re.S)
        assert 'crate::CALLS.with' in bindings
        (work/'live.rs').write_text(bindings+TRACE)
        subprocess.run(['rustc','--edition=2024','--crate-name','cli_k','--crate-type','rlib','-O',
            'live.rs','-L','native=.','-lstatic=emit','-o','libcli_k.rlib'],cwd=work,check=True)
    body=Path('oracle/live.rs').read_text().replace('// AUDIT',ADAPTER if adapted else STOCK)
    if adapted:
        body=body.replace('use crate::typescript::{Node, Noted, Table,', 'use crate::typescript::{Noted,')
        body=Path('oracle/synthetic.rs').read_text()+body.replace('impl Table for ', 'impl Synthetic for ')
        body=body.replace('// DRIVE', 'std::fs::write(&path, "not a contract").unwrap();').replace('// OVERLAY', """
        let from_overlay=|| crate::typescript::design(Some(&path),None,Some(source));
        let from_contract=|| crate::rust::driver::compile_with_input(&path,Some(src));
        """)
    else:
        body=body.replace('// OVERLAY', """
        let from_overlay=|| crate::typescript::design_exports_from(source);
        let from_contract=|| crate::compile_path_for_rust(&path);
        """)
    command=['cargo','test','--offline','--locked',*config,'-p','contract','--lib','--','emit_runtime_calls','--nocapture']
    path=work/(group+'-live.log')
    try:
        symbols.write_text(symbols_src+'\n#[cfg(test)] pub(crate) use types::{emit_checked_cases, emit_checked_sample};\n')
        owner.write_text(owner_src+'\n#[cfg(test)]\n'+Path('oracle/checked_live.rs').read_text())
        entry.write_text(src+'\n#[cfg(test)] mod emit_live {\n'+body+'\n}\n')
        with path.open('w') as log:
            rc=subprocess.call(command,cwd=tree,stdout=log,stderr=subprocess.STDOUT,env={**os.environ,'EMIT_LIVE':str(root)})
    finally:
        entry.write_text(src)
        symbols.write_text(symbols_src)
        owner.write_text(owner_src)
    lines=path.read_text()
    result=re.search('emit calls ([0-9]+)',lines)
    row=dict(command=' '.join(command),exit=rc,answers=int(result[1]) if result else 0)
    generated=re.search('generated clients ([0-9]+)',lines)
    row['generated_per_client']=int(generated[1]) if generated else 0
    checked=re.search('checked owner cases ([0-9]+)',lines)
    row['checked_owner_cases']=int(checked[1]) if checked else 0
    if rc or not result or not generated or not checked: row['failure']=lines[-2000:]
    if adapted: row['bypasses_refused']=row['replacements_refused']=row['answers']
    print(group,'runtime',row)
    return row
