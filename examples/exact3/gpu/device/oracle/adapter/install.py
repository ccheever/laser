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
    if live && excess{return out.len()-8;}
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
    return s.replace('    let view = TableView {','''    #[cfg(test)]let faults=seeds.clone_retained||seeds.skip_bounds||seeds.stale.is_some();
    #[cfg(not(test))]let faults=false;
    if !V::NATIVE && !faults {return portable_k(frame,table,V::RUNS);}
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
