"""Prove that each complete Rust API uses the result of its K call.

The altered bindings still return valid K results, for different inputs.
An adapter which discards the result can pass the ordinary Rust comparison
but must fail this test. Build a separate copy of that bug for each API.
"""
import json,os,re,subprocess
from pathlib import Path
import archive_compare

calls={
    'rust_archive_in':'archive(false,"t","d","p")',
    'rust_archive_args':'archive(true,"t","d","p")',
    'catalogue_flags':'flags("rust-vectors",false)',
    'push_rustflags':'push(&["x"])',
    'archive_recipes':'rows(false)',
}
changes={
    'archive':('triple','b"other" as &[u8]'),
    'recipe':('simulator','!simulator'),
    'flags':('images','!images'),
    'rustflags':('data','b"y" as &[u8]'),
}

def run():
    w=Path(os.environ['W'])
    archive_compare.prepare(w)
    adapter=Path('oracle/adapter/archive.rs')
    entries=set(re.findall(r'^fn (\w+)\(',adapter.read_text(),re.M))-{'archive_row'}
    assert entries==set(calls)
    abi=(w/'abi/catalogue.rs').read_text()
    module=['mod at_ci { pub use super::original::*;']
    for suffix,(arg,value) in changes.items():
        name='at_catalogue_'+suffix
        sig,params=re.search(r'^(pub fn '+name+r'\((.*?)\) -> Result<\w+, LaserError> \{)',abi,re.M).groups()
        names=[s.split(':')[0].strip() for s in params.split(',')]
        assert arg in names
        module.append(sig+f'''
        let {arg}=if super::ALTER.load(super::SeqCst) {{ {value} }} else {{ {arg} }};
        super::original::{name}({','.join(names)})
        }}''')
    module.append('}')
    source=Path('oracle/archive_compare.rs').read_text().split('fn verify_name')[0]
    source=source.replace('mod at_ci;', 'mod original;').replace('adapter/bridge.rs',str(adapter.with_name('bridge.rs').resolve()))
    source=source.replace('adapter/archive.rs',str(adapter.resolve()))
    source+='\n'.join(module)+'''
use std::sync::atomic::{AtomicBool,Ordering::SeqCst};
static ALTER:AtomicBool=AtomicBool::new(false);
fn main(){
'''
    for name,call in calls.items():
        source+=f'''
    ALTER.store(false,SeqCst);
    let want=reference::{call};
    assert_eq!(linked::{call},want);
    ALTER.store(true,SeqCst);
    let actual=std::hint::black_box(linked::{call});
    let result=if cfg!(replace_{name}) {{reference::{call}}} else {{actual}};
    if result==want {{eprintln!("ignored K result: {name}");std::process::exit(9)}}
'''
    path=w/'return_check.rs'
    path.write_text(source+'}\n')
    refused=[]
    for name in [None,*sorted(entries)]:
        cfg=['--cfg','replace_'+name] if name else []
        exe=w/'return_check'
        subprocess.run(['rustc','--edition=2021',*cfg,path,'-L',w,'-lstatic=catalogue','-o',exe],check=True)
        out=subprocess.run([exe],text=True,capture_output=True)
        if not name:
            assert out.returncode==0,out.stderr
        else:
            assert out.returncode==9 and out.stderr.strip()=='ignored K result: '+name,(name,out.stderr)
            refused.append(name)
    result=dict(command='python3 -B oracle/return_check.py',entries=sorted(entries),refused=refused)
    (w/'return_check.json').write_text(json.dumps(result,indent=2)+'\n')
    return result

if __name__=='__main__': print(run())
