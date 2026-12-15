"""Trace only successful returns of generated K FFI wrappers in scratch."""
from pathlib import Path
import re,sys

w=Path(sys.argv[1])
for name in ('pages','projection'):
    s=(w/('abi' if name=='pages' else 'projection')/(name+'.rs')).read_text()
    def trace(m):
        return m[0]+'''
    {
        use std::sync::{OnceLock, atomic::{AtomicBool,Ordering}};
        static MODE: OnceLock<Option<String>> = OnceLock::new();
        static SEEN: AtomicBool = AtomicBool::new(false);
        let mode=MODE.get_or_init(||std::env::var("PAGES_TRACE").ok()).as_deref();
        if mode==Some("all") || (mode==Some("once") && !SEEN.swap(true,Ordering::Relaxed)) {
            eprintln!("PAGES_RETURN '''+m[1]+'''");
        }
    }'''
    pattern=r'pub fn (gc_\w+)\([^\n]*\{\n(?:    [^\n]*\n)*?    LaserError::from_status\(st\)\?;'
    s,n=re.subn(pattern,trace,s)
    assert n==len(re.findall(r'^pub fn gc_',s,re.M))>0,(name,n)
    (w/(name+'-traced.rs')).write_text(s)
