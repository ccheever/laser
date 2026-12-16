from pathlib import Path
import os, shutil,re
def install(crate,work):
    import worker
    worker.install(work/"workspace",work,Path(os.environ["RUST_TREE"]).resolve())
    src=crate/'src'
    (crate/"examples/harvest.rs").unlink(missing_ok=True)
    abi=work/'abi/android_session.rs'
    from adapter.trace import trace
    for name in ('queue','packet','registry'):
        os.environ['ANDROID_'+name.upper()]=str(trace(work/(name+'abi')/(name+'.rs'),work,prefix=name+'_'))
    os.environ['ANDROID_OWNER']=str(trace(work/'appabi/app.rs',work,owner=True))
    os.environ['ANDROID_BINDINGS']=str(trace(abi,work))
    os.environ['ANDROID_LIB']=str(work)
    os.environ['ANDROID_VERIFY']=str(Path('oracle/adapter/dependence.py').resolve())
    os.environ['ANDROID_COMMIT_ROW']=str(Path('vendor/motion/oracle/commit_rows.rs').resolve())
    (crate/'build.rs').write_text("""fn main() {
    let verify=std::env::var("ANDROID_VERIFY").unwrap();
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed={verify}");
    assert!(std::process::Command::new("python3").args(["-B",&verify]).status().unwrap().success());
    println!("cargo:rustc-link-search=native={}",std::env::var("ANDROID_LIB").unwrap());
    println!("cargo:rustc-link-lib=static=android_session");
    println!("cargo:rustc-link-lib=static=app");
    println!("cargo:rustc-link-lib=static=packet");
    println!("cargo:rerun-if-changed={}/libpacket.a",std::env::var("ANDROID_LIB").unwrap());
    println!("cargo:rustc-link-lib=static=registry");
    println!("cargo:rustc-link-lib=static=queue");
    println!("cargo:rerun-if-changed={}/libqueue.a",std::env::var("ANDROID_LIB").unwrap());
    println!("cargo:rerun-if-changed={}/libregistry.a",std::env::var("ANDROID_LIB").unwrap());
    println!("cargo:rerun-if-env-changed=ANDROID_LIB");
    println!("cargo:rerun-if-changed={}/libandroid_session.a",std::env::var("ANDROID_LIB").unwrap());
}""")
    def read(file):return (src/file).read_text()
    def save(file,body):(src/file).write_text(body)
    def chunk(s,a,b,body):
        start=s.index(a)
        return s[:start]+body+s[s.index(b,start+len(a)):]
    save('lib.rs',read('lib.rs')+'\ninclude!(env!("ANDROID_BINDINGS"));\n')
    ranges=read('ranges.rs')
    ranges=ranges.replace('Header::LENT_EXTENT','usize::try_from(crate::ffi::and_range(u32::MAX, 1).unwrap()).unwrap()')
    ranges=chunk(ranges,'        let byte_len = match array','        BorrowedRange {',
                 '        let byte_len = usize::try_from(crate::ffi::and_range(array as u32, count as u64).unwrap()).unwrap();\n')
    save('ranges.rs',ranges.split('// The generated')[0].replace('each_side, Array, Header, Revision, Side, Visit','Array, Revision'))
    adapter=Path('oracle/adapter')
    def code(name):return (adapter/name).read_text()
    runtime=read('runtime_vector.rs').split('fn resolve_paint')[0]
    save('runtime_vector.rs',runtime.replace('use exact_vector::record::{decode_runtime, Geometry, Paint, Record};','')+code('tape.rs')+code('runtime.rs'))
    s='use crate::ffi;\n'+read('session.rs')
    s=chunk(s,'    ticket_key:','    snapshot:', '    k: ffi::AndroidState,\n')
    s=chunk(s,'                ticket_key:','                snapshot:','                k,\n')
    s=s.replace('let worker = Worker::start(INPUT_CAPACITY + 1,','let mut k=ffi::AndroidState::default();\n        let cap=ffi::and_start(&key,&mut k).unwrap();\n        let worker = Worker::start(cap as usize,')
    s=s.replace('(thread::current().id() == self.owner)','(ffi::and_gate(thread::current().id() == self.owner,self.state.is_some()).unwrap()==0)')
    s=chunk(s,'        (ffi::and_gate','    fn open(','''        match ffi::and_gate(thread::current().id()==self.owner,self.state.is_some()).unwrap() {
            0 => Ok(()),
            1 => Err("use the session on its creating thread".into()),
            _ => Err(closed()),
        }
    }

''')
    s=chunk(s,'    let viewport = Viewport {','    let app = app.clone();','''    let mut v=[0;3];
    if !ffi::and_viewport(width,height,density,font_scale,&mut v).unwrap() {
        return Err("supply positive finite viewport, density and font scale".into());
    }
    let [width,height,font]=v.map(f32::from_bits);
    let viewport=Viewport{width,height,font};
''')
    s=s.replace('!published.work.is_empty() || !published.cancelled.is_empty()', '!ffi::and_receive(!published.work.is_empty(),!published.cancelled.is_empty()).unwrap()')
    s=s.replace('if self.live.is_some() {','if ffi::and_present(self.live.is_some(),0).unwrap()==1 {')
    s=s.replace('if let Err(why) = self.snapshot.apply(&revision) {','''let applied=self.snapshot.apply(&revision);
        if ffi::and_present(false,if applied.is_ok(){1}else{2}).unwrap()==4 {
            let why=applied.unwrap_err();''')
    s=chunk(s,'        let sequence = posted.map_err','    fn revision(','''        let committed=ffi::and_posted(&mut self.k,posted.is_ok(),ok,header.whole!=0).unwrap();
        if !committed {return Err(post_error(posted.unwrap_err()))}
        Ok(posted.unwrap())
    }

    fn ticket(&self,revision:u64)->u128 {
        (u128::from(self.k.high)<<64)|u128::from(ffi::and_ticket(&self.k,revision).unwrap())
    }

''')
    s=s.replace('self.ticket(r.header.revision) == ticket','ffi::and_revision(&self.k,true,r.header.revision,ticket as u64,(ticket>>64) as u64).unwrap()')
    s=s.replace('if (header.revision, header.generation) != (revision, generation) {','let action=ffi::and_settle(header.revision,header.generation,revision,generation,ok).unwrap();\n    if action==0 {')
    s=s.replace('state.post_settlement(header, ok)?','state.post_settlement(header, action==1)?')
    s=chunk(s,'    pub fn control_record','/// One kind byte',code('control.rs'))
    s=chunk(s,'    let input = match bytes','            let shown =','''    let request=ffi::and_input(&bytes[..bytes.len().min(6)],&state.k).unwrap();
    let input = match request>>32 {
        0 => {
            let node=request as u32;
''')
    s=s.replace('[1] => Event::Back,','1 => Event::Back,\n        2 => return Err("acknowledge the recovery whole before pressing a node".into()),').replace('[0 | 1, ..] =>','3 =>')
    s=s.replace('Arc<Mutex<bool>>','Arc<Mutex<[u8;1]>>').replace('Mutex::new(false)','Mutex::new([0])')
    s=s.replace('*self.closed.lock().unwrap() = true;', 'ffi::and_wake(&mut *self.closed.lock().unwrap(),true).unwrap();')
    s=s.replace('let closed = gate.lock().unwrap();','let mut closed = gate.lock().unwrap();').replace('if !*closed {','if ffi::and_wake(&mut *closed,false).unwrap() {')
    s=chunk(s,'            let shown =','                input: Box::new(Event::Press',"""            let shown=state.snapshot.item(node);
            let mut event=[0;2];
            if !ffi::and_shown(shown.is_some(),state.snapshot.header.revision,
                shown.map_or(0,|s|s.node.generation),&mut event).unwrap(){
                return Err(crate::message(5));
            }
            Event::Shown {
                revision:event[0],
                generation:event[1] as u32,
""")
    save('session.rs',s)
    from adapter.bridges import bridges
    bridges(read,save,chunk,code)
