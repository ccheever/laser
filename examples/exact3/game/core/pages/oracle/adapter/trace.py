"""Challenge one consumed reply per dispatch entry after a successful FFI call."""
from collections import defaultdict
from pathlib import Path
import re,sys

w=Path(sys.argv[1])
here=Path(__file__).parent
rules={op:methods for op,*methods in map(str.split,(here/'dispatch.txt').read_text().splitlines())}
targets=defaultdict(list)
entries=[]
for line in (here/'perturb.txt').read_text().splitlines():
    op,method,edit=line.split()
    assert method in rules[op] and op not in entries
    entries.append(op)
    targets[method].append((op,edit))
assert entries==list(rules)
targets['gc_pagehash_call'].append(('memo','if cached { out_ret.digest^=1 }'))
targets['gc_bound_take'].append(('take','out_ret.value.word^=1'))
targets['gc_bound_read'].append(('read','out_ret.value.word^=1'))
targets['gc_bound_put'].append(('put','out_ret.key.tag=5'))
targets['gc_ord_labelled'].append(('label','out_ret=0'))
targets['gc_ord_resume'].append(('resume','out_ret=3'))
targets['gc_ticket_key'].append(('key','out_ret.tag=5'))
targets['gc_ticket_commit'].append(('commit','out_ret.code=3'))
seen=set()
for name in ('pages','projection'):
    s=(w/('abi' if name=='pages' else 'projection')/(name+'.rs')).read_text()
    if name=='pages':
        s=s.replace('} // mod ffi',(w/'abi/bridge.rs').read_text()+'} // mod ffi')
    def trace(m):
        symbol=m[1]
        seen.add(symbol)
        extra=''
        if symbol in targets:
            arms=''.join('                Some("'+op+'") => { '+edit+'; eprintln!("PAGES_CHANGED '+op+' '+symbol+'"); }\n'
                         for op,edit in targets[symbol])
            extra+='''
        if mode==Some("challenge") && !std::thread::panicking() {
            match std::env::var("PAGES_ACTIVE").ok().as_deref() {
'''+arms+'''                _ => {}
            }
        }'''
        # A real stream feeds a noninitial command into its next call.
        if symbol in ('gc_paged_map_sorted_reader','gc_paged_map_insert_hinted'):
            extra+='''
        static FEEDBACK: AtomicBool = AtomicBool::new(false);
        if mode==Some("once") && state.command!=0 && !FEEDBACK.swap(true,Ordering::Relaxed) {
            eprintln!("PAGES_FEEDBACK '''+symbol+'''");
        }'''
        return m[0]+'''
    {
        use std::sync::{OnceLock, atomic::{AtomicBool,Ordering}};
        static MODE: OnceLock<Option<String>> = OnceLock::new();
        static SEEN: AtomicBool = AtomicBool::new(false);
        let mode=MODE.get_or_init(||std::env::var("PAGES_TRACE").ok()).as_deref();
        if mode==Some("all") || (mode==Some("once") && !SEEN.swap(true,Ordering::Relaxed)) {
            eprintln!("PAGES_RETURN '''+symbol+'''");
        }'''+extra+'''
    }'''
    pattern=r'pub fn (gc_\w+)\([^\n]*\{\n(?:    [^\n]*\n)*?    LaserError::from_status\(st\)\?;'
    s,n=re.subn(pattern,trace,s)
    assert n==len(re.findall(r'^pub fn gc_',s,re.M))>0,(name,n)
    (w/(name+'-traced.rs')).write_text(s)
assert not set(targets)-seen
