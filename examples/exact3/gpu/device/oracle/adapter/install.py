"""Generate a private adapter workspace. No edits to the pinned checkout or tests."""
from pathlib import Path
import shutil,re,os,json
s=Path(os.environ['S'])
r=Path(os.environ['R'])
a=Path(__file__).parent
work=s/'integrated'
d=work/'device'
for dest in (d,work/'web/fixture'):
    source=r.parent/dest.relative_to(work)
    shutil.copytree(source,dest,dirs_exist_ok=True)
for path in ('ring','wgpu','web/tests','web/reply-schema.mjs'):
    if not (work/path).exists():(work/path).symlink_to(r.parent/path)
(work/'Cargo.toml').write_text('[workspace]\nmembers=["device","web/fixture"]\nresolver="2"\n')
# Run the pinned generator in place in check-only mode. The test binary uses
# the unmodified generator and conversion tables in the reference tree.
(d/'generate-reader.mjs').write_text('import '+json.dumps(str(r/'generate-reader.mjs'))+';\n')
def edit(file,replace):
    path=d/'src'/(file+'.rs')
    path.write_text(replace(path.read_text()))
def load(name):return (a/name).read_text()
def fn(s,name,body):
    start=s.index('{',s.index('fn '+name+'('))
    i=start+1
    level=1
    while level:
        level+=(s[i]=='{')-(s[i]=='}')
        i+=1
    return s[:start+1]+'\n'+body+'\n'+s[i-1:]
def wire(s):
    anchor='impl crate::wire::Wire for $name {'
    p,q,r=s.split(anchor)
    s=p+load('record.in')+anchor+q+load('variants.in')+anchor+r
    s=fn(s,'encode_into','''let scanned=crate::flat::encode(frame,out,u32::from(live));
    #[cfg(all(test,debug_assertions))]
    if live && excess{let n=out.len()-8;let sum=gd_api::ffi::gd_checksum(out,n as u32).unwrap();out[n..].copy_from_slice(&sum.to_le_bytes());return n;}
    scanned''')
    s=fn(s,'decode','crate::flat::decode(bytes,0)')
    s=fn(s,'decode_live','crate::flat::decode(bytes,1)')
    s=fn(s,'checksum','gd_api::ffi::gd_checksum(bytes,bytes.len() as u32).unwrap()')
    return s
edit('wire',wire)
def replies(s):
    s=fn(s,'reply_schema','crate::flat::schema(true)')
    s=fn(s,'reply_examples','crate::flat::examples()')
    s=fn(s,'encode_replies','let mut v=vec![];crate::flat::encode(&replies.to_vec(),&mut v,2);v')
    return fn(s,'decode_replies','crate::flat::decode(bytes,2)')
edit('replies',replies)
edit('javascript',lambda s:fn(fn(s,'frame_schema','crate::flat::schema(false)'),'frame_corpus','crate::flat::corpus()'))
edit('lifecycle',lambda s:fn(s,'apply',load('life.in')))
def lib(s):
    s=s.replace('mod lifecycle;','mod flat;\nmod lifecycle;')
    s=s[:s.index('pub struct Recorder {')]+load('recorder.in')+s[s.index('#[cfg(test)]\nmod coverage;'):]
    s=s.replace('self.0.checked_add(1).expect("submission ids exhausted")','std::num::NonZeroU64::new(gd_api::ffi::gd_next(self.0).unwrap()).expect("submission ids exhausted").get()')
    return fn(s,'presentation_outcome','''
    use crate::flat::Flat;
    let mut w=vec![0];
    let b=self.pack(&mut w) as usize;
    let p=if w[b]==8 {w[w[b+1] as usize]}else{0};
    match gd_api::ffi::gd_outcome(w[b],p).unwrap(){
        0=>Some(Presentation::Presented{at:u64::read(&w,w[w[b+1] as usize+1])}),
        1=>Some(Presentation::PresentSkipped),2=>Some(Presentation::NotReported),_=>None
    }''')
edit('lib',lib)
def types(s):
    for name in ['block_size','is_compressed','required_capability','block_rows']:
        s=s.replace('const fn '+name,'fn '+name)
    for name,body in [('block_size','let b=gd_api::ffi::gd_block(*self as u32).unwrap();(b,b)'),
        ('is_compressed','gd_api::ffi::gd_compressed(*self as u32).unwrap()'),
        ('required_capability','match gd_api::ffi::gd_cap(*self as u32).unwrap(){5=>Some(Capability::TextureCompressionAstc),6=>Some(Capability::TextureCompressionBc),_=>None}'),
        ('block_rows','gd_api::ffi::gd_rows(*self as u32,height).unwrap()'),
        ('row_bytes','gd_api::ffi::gd_row(*self as u32,width).unwrap()'),
        ('bytes_per_pixel','gd_api::ffi::gd_pixel(*self as u32).unwrap()'),
        ('bytes_per_block','gd_api::ffi::gd_bytes(*self as u32).unwrap()'),
        ('has','gd_api::ffi::gd_has(self.0,capability as u32).unwrap()'),
        ('contains','gd_api::ffi::gd_contains(self.0,other.0).unwrap()')]:
        s=fn(s,name,body)
    return s
edit('types',types)
labels=re.findall('b"([^"]+)"',Path('wire.lsrk').read_text())
labels+=re.findall(r'const gd_(\w+)_\w+: u32=',Path('schema.lsrk').read_text())
(d/'src/flat.rs').write_text(load('flat.rs')+'\nconst LABELS:&[&str]=&'+json.dumps(sorted(set(labels)))+';\n')
for dest in (d,work/'web/fixture'):
    source=r.parent/dest.relative_to(work)
    for f in list(source.glob('tests/**/*.rs'))+list(source.glob('src/*tests.rs')):
        assert f.read_bytes()==(dest/f.relative_to(source)).read_bytes()
def validator(s):
    s=s[:s.index('pub struct ValidationView')]+load('view.in')+s[s.index("impl<'a> Validator<'a> {",s.index('pub struct ValidationView')):]
    s=s[:s.index('        let result = if V::NATIVE {')]+s[s.index('        if let Err(mut reason)'):]
    return s.replace('    let view = TableView {','''    #[cfg(test)]let faults=seeds.clone_retained||seeds.skip_bounds||seeds.stale.is_some();
    #[cfg(not(test))]let faults=false;
    if !faults {return validate_k(frame,table,extension);}
    let view = TableView {''')+'\n'+load('validate.in')
edit('validate',validator)
(work/'Cargo.lock').write_text('''version = 4
[[package]]
name = "exact-gpu-device"
version = "0.1.0"
[[package]]
name = "exact-gpu-web-fixture"
version = "0.1.0"
dependencies = ["exact-gpu-device"]
''')
def pacing(s):
    s=s.replace('epoch: AtomicU64,\n    feedback: AtomicBool,','words: std::sync::Mutex<[u64;3]>,')
    s=s[:s.index('impl Signal {')]+'''impl Signal {
    fn request(&self,op:u32,observed:u64)->u64{
        gd_api::ffi::gd_notice(&mut *self.words.lock().unwrap(),op,self.interrupt_wait.is_some(),observed).unwrap()
    }
    fn notify(&self,op:u32){
        let actions=self.request(op,0);
        if actions&1!=0 {self.interrupt_wait.as_ref().unwrap()();}
        if actions&2!=0 {self.thread.get().unwrap().unpark();}
    }
}
'''+s[s.index('/// The frame thread\'s wake.'):]
    s=fn(s,'bind','''let mut w=self.shared.words.lock().unwrap();
        let ok=gd_api::ffi::gd_notice(&mut *w,2,false,0).unwrap();
        if ok==1{self.shared.thread.set(thread::current()).unwrap();}
        drop(w);assert_eq!(ok,1,"new frame thread");''')
    s=fn(s,'interrupted','self.shared.request(1,self.observed)!=0')
    s=fn(s,'take_feedback','self.shared.request(3,0)!=0')
    s=fn(s,'replies_ready','self.shared.notify(4)')
    s=fn(s,'signal','self.shared.notify(5)')
    return s.replace('self.shared.epoch.load(SeqCst)','self.shared.request(0,0)')
edit('pacing',pacing)
def descriptors(s):
    s=fn(s,'reads_constant','''use crate::flat::Flat;
        let mut w=vec![0];let at=self.pack(&mut w);
        gd_api::ffi::gd_blend(&w,at).unwrap()''')
    s=fn(s,'default','''use crate::flat::Flat;
        let mut w=[0;140];w[0]=128;
        let at=gd_api::ffi::gd_stencil(&mut w).unwrap();
        Self::read(&w,at)''')
    return fn(s,'picture','''use crate::flat::Flat;
        let mut w=vec![0];let at=self.pack(&mut w);
        match gd_api::ffi::gd_picture_index(&w,at).unwrap(){
            0=>None,i=>match &self.commands[i as usize-1]{
                Command::Present{target}=>Some(target),_=>unreachable!()
            }
        }''')
edit('types',descriptors)
def shared(s):
    s=fn(s,'check_sampler','''let e=gd_api::ffi::gd_sampler(d.mag as u32,d.min as u32,d.mipmap as u32,anisotropy as u32).unwrap();
    if e==0{return Ok(())}
    Err(reason_k(&[0;128],e))''')
    s=fn(s,'arena','''let e=gd_api::ffi::gd_arena(frame.bytes.len().try_into().unwrap(),range.offset,range.length,cfg!(target_arch="wasm32")).unwrap();
    if e!=0{return Err(reason_k(&[0;128],e))}
    Ok(&frame.bytes[range.offset as usize..][..range.length as usize])''')
    return s+'''
fn reason_k(w:&[u32],code:u32)->String{
    let mut msg=[0;512];
    let n=gd_api::ffi::gd_reason(w,&mut msg,code).unwrap();
    assert_ne!(n,0);
    String::from_utf8(msg[..n as usize].to_vec()).unwrap()
}
'''
edit('validate',shared)
edit('lifecycle',lambda s:fn(s,'may_submit','''let a=self.state;
    let bits=a.attached.is_some() as u32+2*a.resting as u32+4*a.hidden as u32+8*a.interrupted as u32+16*a.lost as u32;
    gd_api::ffi::gd_may_submit(bits).unwrap()'''))
edit('validate',lambda s:fn(s,'create_key','''use crate::flat::Flat;
    let mut w=vec![0];let p=c.pack(&mut w) as usize;
    let k=gd_api::ffi::gd_kind(w[p]).unwrap();
    (k<10).then(||(Kind::read(&w,k),w[w[p+1] as usize]))'''))
edit('validate',lambda s:s.replace('self.draw(indexed)?','self.seed_draw(indexed)?').replace(
    'fn draw(&self, indexed: bool)','fn seed_draw(&self, indexed: bool)')+load('draw.in'))
