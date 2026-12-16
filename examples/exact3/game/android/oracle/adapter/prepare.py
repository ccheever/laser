"""Install shims only in the scratch workspace. Leave test modules byte-identical."""
import ast
import os
import shutil
from pathlib import Path

here = Path(__file__).resolve().parent
root = here.parents[1]
tree = Path(os.environ['RUST_TREE']).resolve()
stage = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'ga-overlay'
src = stage/'game/android/src'

def body(text, name, replacement, after=''):
    start=text.index('{',text.index('fn '+name,text.index(after)))
    depth=1
    end=start
    while depth:
        end+=1
        depth+=(text[end]=='{')-(text[end]=='}')
    return text[:start+1]+'\n'+replacement+'\n'+text[end:]

def swap(text, old, new):
    assert text.count(old)==1,old
    return text.replace(old,new)

def prepare(work):
    stage.mkdir(exist_ok=True)
    for path in tree.iterdir():
        if path.name not in ['game','.git','target'] and not (stage/path.name).exists():
            (stage/path.name).symlink_to(path)
    (stage/'game').mkdir(exist_ok=True)
    for path in (tree/'game').iterdir():
        dest=stage/'game'/path.name
        if path.name not in ['android','target'] and not dest.exists():
            if path.is_file(): shutil.copy2(path,dest)
            else: dest.symlink_to(path)
    shutil.copytree(tree/'game/android',src.parent,dirs_exist_ok=True)
    for path in here.glob('*.rs'):
        shutil.copyfile(path,src/path.name)
    lib=(src/'lib.rs').read_text()
    lib=swap(lib,'#![forbid(unsafe_code)]','''#![deny(unsafe_code)]
#[allow(unsafe_code,dead_code,unused_imports)]
mod k {
    include!("bindings.rs");
}''')
    (src/'lib.rs').write_text(lib)
    shutil.copyfile(work/'abi/api.rs',src/'bindings.rs')
    (src.parent/'build.rs').write_text('''fn main() {
    println!("cargo:rerun-if-env-changed=GA_ARCHIVE");
    println!("cargo:rustc-link-search=native={}",std::env::var("GA_ARCHIVE").unwrap());
    println!("cargo:rustc-link-lib=static=ga");
}''')
    os.environ['GA_ARCHIVE']=str(work)
    # Materialize the Rust constant from the committed K bytes.
    rows=[ast.literal_eval(line.split('=',1)[1]) for line in (root/'keys.lsrk').read_text().splitlines() if line.startswith('const ga_')]
    codes,names=rows
    table=''.join(f'    ({code}, "{names[i*12:i*12+12].decode().strip()}"),\n' for i,code in enumerate(codes))
    (src/'keys.rs').write_text('pub const KEY_TABLE:&[(i32,&str)]=&[\n'+table+'''];
pub fn android_keycode_to_physical(keycode:i32)->Option<&'static str>{
    let id=crate::k::ga_key(keycode).unwrap();
    id.checked_sub(1).map(|i|KEY_TABLE[i as usize].1)
}
''')
    save=src/'save.rs'
    original=(tree/'game/android/src/save.rs').read_text()
    save.write_text(save.read_text()+original[original.index('#[cfg(any(target_os'):])
    path=src/'input.rs'
    original=(tree/'game/android/src/input.rs').read_text()
    prefix=original[:original.index('#[derive(Clone, Copy, Debug)]\nstruct ActivePointer')]
    path.write_text(prefix+path.read_text()+original[original.rindex('#[cfg(test)]'):])
    adapt()
    for path in (tree/'game/android').rglob('*.rs'):
        if 'tests' in path.parts or path.name.endswith('_tests.rs'):
            assert (src.parent/path.relative_to(tree/'game/android')).read_bytes()==path.read_bytes()
    return stage/'game'

def adapt():
    surface()
    carrier()

def surface():
    path=src/'vulkan.rs'
    code=body(path.read_text(),'select_capabilities','Capabilities(crate::k::ga_caps(supported.0).unwrap())')
    code=body(code,'detach_surface<D:', '''
    let mut q=0;
    let mut failed=false;
    let mut error=None;
    loop {
        q=crate::k::ga_detach(*attached,q,failed).unwrap();
        failed=match q {
            0|1=>{*attached=false; return Ok([Closure::Released,Closure::DeviceLost][q as usize]);}
            2=>return Err(Refusal(error.unwrap())),
            3|5=>d.is_lost(),
            4=>{error=d.detach_surface(SURFACE).err();error.is_some()}
            _=>unreachable!()
        };
    }''')
    code=swap(code,'self.attached = true;', 'self.attached=crate::k::ga_surface(self.attached,0,true).unwrap();')
    code=body(code,'fits(', 'crate::k::ga_surface(self.attached,2,true).unwrap()')
    code=body(code,'close_lost(', 'self.attached=crate::k::ga_surface(self.attached,3,true).unwrap();')
    path.write_text(code)

def carrier():
    path=src/'host.rs'
    code=swap(path.read_text(),'saves.last_written().seq.saturating_add(1)','crate::k::ga_sequence(saves.last_written().seq,true).unwrap()')
    code=swap(code,'self.next_seq += 1;', 'self.next_seq=crate::k::ga_sequence(self.next_seq,false).unwrap();')
    code=swap(code,'if self.outputs.len() == OUTPUTS {','''let drops=crate::k::ga_output(self.outputs.len() as u32,self.dropped).unwrap();
        if drops!=self.dropped {''')
    code=swap(code,'self.dropped += 1;', 'self.dropped=drops;')
    path.write_text(code)
    path=src/'pump.rs'
    code=swap(path.read_text(),'if self.overflow == 0 {','if !crate::k::ga_overflow(self.overflow as u64).unwrap() {')
    code=swap(code,'impl Pictured {','''fn picture_packet(first: FirstPicture) -> crate::k::GaPicture {
    first.map(|(id,p)|crate::k::GaPicture{id:id.0,kind:p as u32+1}).unwrap_or_default()
}
fn picture_kind(kind:u32)->Option<Pictured>{
    [None,Some(Pictured::Presented),Some(Pictured::Queued)][kind as usize]
}
impl Pictured {''')
    code=body(code,'latch(','''
    let Reading::Picture{id,outcome,..}=reading else{return};
    let kind=match outcome{
        Presentation::Presented{..}=>1,Presentation::NotReported=>2,Presentation::PresentSkipped=>0
    };
    let next=crate::k::ga_picture(picture_packet(*first),id.0,kind).unwrap();
    *first=picture_kind(next.kind).map(|p|(SubmissionId(next.id),p));
''')
    code=body(code,'settled(','''picture_kind(crate::k::ga_settled(picture_packet(first),unsettled.is_some(),unsettled.map_or(0,|x|x.0)).unwrap())''')
    code=swap(code,'''edge.edge != Lifecycle::Destroy
                    && (edge.input_ns < at || (!loss && edge.input_ns == at))''',
              '''crate::k::ga_edge(edge.edge == Lifecycle::Destroy,edge.input_ns,at,loss).unwrap()''')
    code=code.replace('while self.posted < NOTICES {','while crate::k::ga_room(self.posted as u32).unwrap() {')
    code=swap(code,'if !self.idle() && self.saves == loss {','''let decision=crate::k::ga_flush(self.idle(),self.saves as u64,loss as u64,matches!(value,Posted::Focus{focused:true,..})).unwrap();
                        if decision==0 {''')
    code=swap(code,'if matches!(value, Posted::Focus { focused: true, .. }) {','if decision==2 {')
    code=swap(code,'held.shell.end_requested() && !held.ending','crate::k::ga_lease(held.shell.end_requested(),held.ending).unwrap()')
    code=swap(code,'!self.stopped && !self.destroyed && !self.held.is_empty()','crate::k::ga_drive(self.stopped,self.destroyed,!self.held.is_empty()).unwrap()')
    a=code.index('            let deadline = match next')
    b=code.index('\n        }\n    }\n}',a)
    code=code[:a]+'''            let (sleep,at,now)=match next{
                Next::Sleep(HostTime(at))=>(true,at,mount.host().monotonic().0),
                Next::Rest=>(false,0,0),
                Next::Frame=>continue,
            };
            let waiting=!self.outbox.is_empty() || self.input.waiting()!=0
                || (!self.removals.is_empty() && !self.idle()) || has_unsent_posts;
            let wait=crate::k::ga_wait(sleep,at,now,audio_retry.is_some(),
                audio_retry.map_or(0,|d|d.as_nanos().min(u64::MAX as u128) as u64),waiting).unwrap();
            if !sleep && audio_retry.is_none() && !waiting {std::thread::park();}
            else {std::thread::park_timeout(Duration::from_nanos(wait));}'''+code[b:]
    path.write_text(code)
