"""Inject faults into the real Rust test bindings, one entry at a time."""
import json
import re


def entries(work):
    return re.findall(r'^pub fn (web_\w+)\(', (work/'webcensus.rs').read_text(), re.M)


def install(work):
    source=(work/'webcensus.rs').read_text()
    names=entries(work)
    assert names and len(set(names))==len(names)
    for i,name in enumerate(names):
        pattern=r'(pub fn '+name+r'\([^\n]+\{\n)(.*?LaserError::from_status\(st\)\?;\n)(\s+Ok\(out_ret\))'
        m=re.search(pattern,source,re.S)
        assert m,name
        scalar=re.search(r'Result<(\w+),',m[1])[1]
        reply='saved!=0' if scalar=='bool' else f'saved as {scalar}'
        body=(m[1]+'    let fault=super::FAULT.load(std::sync::atomic::Ordering::Relaxed);\n'
              +f'    if fault=={4*i+1} {{ return Ok(Default::default()); }}\n'
              +m[2]+f'    if fault=={4*i+2} {{ return Ok(Default::default()); }}\n'
              +f'    if fault=={4*i+3} {{ let saved=super::replay({i}); return Ok({reply}); }}\n'
              +f'    if fault!=0 {{ super::returned({i},out_ret as u64); }}\n'+m[3])
        source=source[:m.start()]+body+source[m.end():]
    source+=f'\npub const PROBES:[&str;{len(names)}]={json.dumps(names)};\n'
    source+='''
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
static FAULT: AtomicUsize=AtomicUsize::new(0);
thread_local! {
    static ANSWERS:std::cell::RefCell<Vec<Vec<u64>>>=std::cell::RefCell::new(vec![Vec::new();PROBES.len()]);
    static USED:std::cell::RefCell<Vec<usize>>=std::cell::RefCell::new(vec![0;PROBES.len()]);
}
pub fn fault(i:usize,mode:usize) {
    USED.with(|v| v.borrow_mut().fill(0));
    FAULT.store(if mode==0 {0} else {4*i+mode}, Relaxed);
}
fn returned(i:usize,value:u64) {
    if FAULT.load(Relaxed)==usize::MAX {
        ANSWERS.with(|v| v.borrow_mut()[i].push(value));
    }
    USED.with(|v| v.borrow_mut()[i]+=1);
}
pub fn capture() { FAULT.store(usize::MAX,Relaxed); }
fn replay(i:usize)->u64 {
    static NEXT:AtomicUsize=AtomicUsize::new(0);
    ANSWERS.with(|v|{
        let values=v.borrow();
        let n=NEXT.fetch_add(1,Relaxed);
        if n+1==values[i].len() {NEXT.store(0,Relaxed);}
        values[i][n]
    })
}
pub fn forwarded(i:usize)->bool {
    let expected=ANSWERS.with(|v| v.borrow()[i].len());
    expected>0 && USED.with(|v|v.borrow()[i])==expected
}
'''
    dest=work/'oracle_bindings.rs'
    dest.write_text(source)
    return dest
