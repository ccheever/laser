"""Negative controls on the generated Rust entry points used by this adapter."""
from pathlib import Path
import re

def entries():
    # The record-only functions are consumed by the joined K tests.
    src='\n'.join(Path(name).read_text() for name in Path('sources.txt').read_text().splitlines())
    return {name for name,args in re.findall(r'^pub fn (cli_\w+)\((.*?)\)',src,re.M) if 'Cli' not in args}

def check_entries(src):
    code='\n'.join((src/('forma_'+name+'.rs')).read_text() for name in ('walk','check','scrub'))
    used=set(re.findall(r'fw::(cli_\w+)\(',code))
    assert entries()<=used,entries()-used

def build(work,code):
    # In this probe alone, give each binding a path that returns the exact
    # successful scalar Rust observed before, without calling the library.
    # Use admitted empty or zero inputs. The test here is the call witness,
    # not the semantics of the returned status or the output loans.
    args={'u32':'0','u64':'0','i64':'0','bool':'false','&[u32]':'&[]','&[u8]':'&[]',
          '&mut [u32]':'&mut [0;400]','&mut [u8]':'&mut [0;400]'}
    tests={}
    def patch(m):
        name,params=m.groups()
        if name not in entries(): return m[0]
        values=','.join(args[a.split(': ')[1]] for a in params.split(', '))
        tests[name]=f'''{{
    let value=ffi::{name}({values}).unwrap();
    assert!(witness("{name}"));
    std::env::set_var("SKIP_ENTRY","{name}");
    std::env::set_var("PRIOR_VALUE",value.to_string());
    assert_eq!(value,ffi::{name}({values}).unwrap());
    assert!(!witness("{name}"));
    std::env::remove_var("SKIP_ENTRY");
}}'''
        return m[0]+f'''
    if std::env::var("SKIP_ENTRY").as_deref()==Ok("{name}") {{
        return Ok(std::env::var("PRIOR_VALUE").unwrap().parse().unwrap());
    }}
'''
    body=re.sub(r'pub fn (cli_\w+)\((.*?)\) -> Result<\w+, LaserError> \{',patch,code)
    assert tests.keys()==entries(),entries()-tests.keys()
    probe='''
fn witness(name:&str)->bool {
    let log="control-hits.txt";
    let hits=std::fs::read_to_string(log).unwrap_or_default();
    if !hits.is_empty() {std::fs::remove_file(log).unwrap();}
    hits.lines().eq([name])
}
fn main(){
    let _=std::fs::remove_file("control-hits.txt");
    std::env::set_var("FW_SUCCESS_LOG","control-hits.txt");
    std::env::remove_var("SKIP_ENTRY");
'''
    (work/'controls.rs').write_text(body+probe+'\n'.join(tests.values())+'\n}\n')
    return sorted(tests)
