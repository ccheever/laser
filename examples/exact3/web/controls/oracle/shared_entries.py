"""Exercise each adapter method that shares a K flag or fragment entry."""
from pathlib import Path
import os,re
from probes import routine

def check(work,run):
    # reference.rs contains the unmodified Hooks impls from facts and text.
    source=(work/'reference.rs').read_text().split('fn main()')[0]
    hooks=Path('oracle/adapter/hooks.rs').read_text()
    source+='\n'.join(routine(hooks,n) for n in ['grown','written','intern'])
    source+='''
mod bindings { include!(env!("BINDINGS")); }
mod k {
    pub use super::bindings::ffi::LaserError;
    use std::cell::Cell;
    thread_local! {
        pub static INPUT: Cell<Option<u64>> = Cell::new(None);
        pub static COUNT: Cell<u32> = Cell::new(0);
    }
    fn returned<T>(v: Result<T,LaserError>) -> Result<T,LaserError> {
        if v.is_ok() { COUNT.set(COUNT.get()+1); }
        v
    }
    pub fn web_control_flags(bits:u64)->Result<u32,LaserError>{
        returned(super::bindings::ffi::web_control_flags(INPUT.get().unwrap_or(bits)))
    }
    pub fn web_control_fragment(bits:u64,op:u32,arg:u8,d:&mut [u8])->Result<i64,LaserError>{
        returned(super::bindings::ffi::web_control_fragment(INPUT.get().unwrap_or(bits),op,arg,d))
    }
}
impl Hooks {
'''
    source+='\n'.join(routine(hooks,n) for n in ['control_bit','control_fragment'])
    entries=[]
    for path in sorted(Path('oracle/adapter').glob('*.rs')):
        body=path.read_text()
        for name in re.findall(r'(?m)^    pub\([^)]+\) fn (\w+)\(',body):
            item=routine(body,name)
            if not re.search(r'self\.control_(?:bit|fragment)\(',item):continue
            args='true' if 'only: bool' in item else ''
            # Keep the K call even in the faulty build. Discard its answer
            # and substitute the original Rust method on the original input.
            call=f'{name}({args})'
            copied=item.replace('fn '+name+'(', 'fn live_'+name+'(').replace('pub(super) ','')
            source+=copied.rsplit('}',1)[0].replace('{\n', '{\n        let answer={\n',1)
            source+='''        };
        #[cfg(bypass="'''+name+'''")]
        { let _=answer; return self.'''+call+'''; }
        #[cfg(not(bypass="'''+name+'''"))]
        answer
    }
'''
            entries.append((name,call))
    assert entries
    source+='''}
fn main(){
    assert_eq!(grown(1<<30),Some(1<<31));
    assert_eq!(grown(1<<31),Some(u32::MAX as usize));
    assert_eq!(grown(u32::MAX as usize-1),Some(u32::MAX as usize));
    assert_eq!(grown(u32::MAX as usize),None);
'''
    for name,call in entries:
        source+='''
    {
        let mut distinguished=false;
        for i in 0..256 {
            let h=state(i*0x9012901);
            k::INPUT.set(None);
            k::COUNT.set(0);
            assert_eq!(h.live_CALL,h.CALL);
            assert!(k::COUNT.get()>0,"missing return NAME");
            let other=state(if i%2==0 {0x1ffffffffff} else {1536});
            if h.CALL==other.CALL {continue}
            k::INPUT.set(Some(other.control_mask()));
            k::COUNT.set(0);
            assert_eq!(h.live_CALL,other.CALL,"ignored K result NAME");
            assert!(k::COUNT.get()>0);
            distinguished=true;
            break;
        }
        assert!(distinguished,"no distinguishing input NAME");
    }
'''.replace('CALL',call).replace('NAME',name)
    src=work/'shared_entries.rs'
    src.write_text(source+'}\n')
    out=work/'shared_entries'
    refused=[]
    for name in ['',*[n for n,_ in entries]]:
        flags=['--cfg','bypass="'+name+'"'] if name else []
        run('rustc','--edition=2021',src,'-L',work,'-lstatic=controls','-o',out,*flags,
            env=dict(os.environ,BINDINGS=str(work/'controls.rs')))
        if name:
            # Only the per-method differential assertion counts as a refusal.
            import subprocess
            trial=subprocess.run([out],text=True,capture_output=True)
            assert trial.returncode and 'ignored K result '+name in trial.stderr,trial.stderr[-350:]
            refused.append(name)
        else:run(out)
    return dict(entries=len(entries),refused=refused)
