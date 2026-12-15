"""Record successful K calls by test without changing the tests or the generated bindings."""
import re
from pathlib import Path

def wrap(work):
    source=(work/'abi/origin.rs').read_text()
    code='''#[path="abi/origin.rs"] mod raw;
use raw::ffi::LaserError;
use std::io::Write;
thread_local! {
    static HIT:std::cell::RefCell<std::collections::HashSet<&'static str>>=Default::default();
}
fn skip(entry:&str)->bool {
    static SKIP:std::sync::OnceLock<Option<String>>=std::sync::OnceLock::new();
    SKIP.get_or_init(||std::env::var("EO_SKIP").ok()).as_deref()==Some(entry)
}
fn hit(entry:&'static str) {
    if !HIT.with(|seen|seen.borrow_mut().insert(entry)) {return}
    let Some(dir)=std::env::var_os("EO_OUT") else {return};
    let name=std::env::current_exe().unwrap();
    let key=name.file_name().unwrap().to_str().unwrap();
    let case=std::thread::current();
    let mut file=std::fs::OpenOptions::new().create(true).append(true)
        .open(std::path::Path::new(&dir).join("origin-hits")).unwrap();
    writeln!(file,"{}\\t{}\\t{}",key,case.name().unwrap_or("-"),entry).unwrap();
}
'''
    for signature,fn,args in re.findall(r'^(pub fn (eo_\w+)\(([^)]*)\) -> Result<[^\n]+?\{)',source,re.M):
        actual=','.join(a.split(':')[0].strip() for a in args.split(',') if a)
        code+=f'{signature}\n if skip("{fn}") {{ eprintln!("skipped {fn}"); return Err(LaserError::ContractViolation); }}\n let answer=raw::{fn}({actual}); if answer.is_ok() {{ hit("{fn}") }} answer\n}}\n'
    (work/'origin-hits').write_text('')
    (work/'calls.rs').write_text(code)

def report(work):
    cases={}
    for row in (work/'origin-hits').read_text().splitlines():
        binary,case,entry=row.split('\t')
        binary=re.sub(r'-[0-9a-f]{16}$','',binary)
        cases.setdefault((binary,case),set()).add(entry)
    rows=['binary\ttest\tentries']
    for (binary,case),entries in sorted(cases.items()):
        rows.append(f"{binary}\t{case}\t{','.join(sorted(entries))}")
    return '\n'.join(rows)+'\n'
