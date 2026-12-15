"""Scratch-only ABI overlay. Keep test functions byte-for-byte, replace
implementation bodies, and reuse field declarations for trusted FFI values."""
import os, re, shutil, sys
from pathlib import Path
S=Path(os.environ['S'])
R=Path(os.environ['R'])
record=sys.argv[1]=='record'
root=S/('capture' if record else 'integrated')
shutil.copytree(R,root,dirs_exist_ok=True)
src=root/'manifest/src'
def read(path):
    return (R/'manifest/src'/path).read_text()
def body(s,name,replace):
    start=s.index('{',s.index('fn '+name+'('))
    end=s.index('\n' + ('    ' if s[s.rfind('\n',0,start)+1:start].startswith('    ') else '')+'}',start)
    return s[:start+1]+'\n'+replace+s[end:]
def call(op,inp,cfg='0',how='unit'):
    if not record and how in ('unit','result','decode'):
        for arg in ['self','fragment','&limits','&(targets as u64)','&fragment.cloned()']:
            inp=inp.replace('pack('+arg+')','crate::file::checked_pack('+arg+')?')
        inp=inp.replace('pack(&entries.to_vec())','crate::file::checked_list(entries)?')
    c=f'crate::bridge::run({op},{cfg},&({inp}))'
    return {'unit':c+'.map(|_|())','result':c,'unpack':f'unpack(&{c}.unwrap())',
            'decode':f'{c}.map(|b|unpack(&b))' if record else f'{c}.and_then(|b|crate::file::checked_unpack(&b))','array':c+'.unwrap().try_into().unwrap()',
            'bool':c+'.unwrap()==[1]'}[how]
def save(path,s):
    (src/path).write_text('use crate::file::{pack,unpack};\n'+s.replace('//!','//'))
lib=read('lib.rs')
lib=body(lib,'binding_kind_compatible',call(0,'[layout_kind as u8,reflected_kind as u8]',how='bool'))
lib=body(lib,'serves',('' if record else 'if !file::small(entry)||!file::small_list(layouts){return file::serves_large(entry,layouts)}\n')+call(1,'[pack(entry),pack(&layouts.to_vec())].concat()',how='bool'))
lib=body(lib,'stage',('' if record else '''
if name.len()>1<<20 || !file::small(self) {
    let library=self.stages.iter().position(|s|file::matches_name(stage,s.stage,name,s.entry_wgsl.as_bytes()))?;
    let entry=self.reflection.entries.iter().find(|e|file::matches_name(stage,e.stage,name,e.name.as_bytes()))?;
    return Some(MetalStage{entry,slots:&self.stages[library],library})
}
''')+'''
let result=crate::bridge::run(2,stage as u32,&[pack(self),name.to_vec()].concat()).unwrap();
if result.is_empty() { return None }
let i=u32::from_le_bytes(result[..4].try_into().unwrap()) as usize;
let library=u32::from_le_bytes(result[4..].try_into().unwrap()) as usize;
Some(MetalStage{entry:&self.reflection.entries[i], slots:&self.stages[library],library})
''')
lib=lib.replace('#![forbid(unsafe_code)]','#![allow(unused_imports,dead_code)]\nmod bridge;\nuse file::pack;')
(src/'lib.rs').write_text(lib)
s=read('hash.rs')
s=s[:s.index('fn compress(')]+s[s.index('pub fn vertex_layouts_digest'):]
s=body(s,'sha256',call(3,'data',how='array') if record else 'crate::bridge::sha(3,data)')
s=body(s,'vertex_layouts_digest',call(4,'pack(&layouts.to_vec())',how='array') if record else 'crate::file::streamed_layouts(layouts)')
s=body(s,'shader_text_key','exact_gpu_device::ShaderKey('+(call(5,'wgsl.as_bytes()',how='array') if record else 'crate::bridge::sha(5,wgsl.as_bytes())')+')')
save('hash.rs',s)
s=read('dxil.rs')
s=s[:s.index('const MD5_INIT')]+s[s.index('#[cfg(test)]'):]
s=body(s,'container_checksum',call(6,'container',how='array') if record else 'crate::bridge::checksum(container)')
s=body(s,'md5',call(7,'data',how='array'))
s=s[:s.index('fn word(')]+s[s.index('pub fn check_container'):]
s=body(s,'check_container',call(8,'bytes','entry.stage as u32'))
s=body(s,'digest',call(9,'pack(self)',how='array') if record else 'crate::file::streamed_digest(36,self)')
s=body(s,'verify',call(10,'pack(self)'))
save('dxil.rs',s)
s=read('vulkan/mod.rs')
s=s[:s.index('fn instructions(')]+s[s.index('#[derive'):]
s=body(s,'spirv_uses_f16',call(11,'crate::bridge::words(words)',how='bool') if record else 'crate::bridge::uses_f16(words)')
s=body(s,'spirv_compute_local_size',('' if record else 'if words.len()>=(u32::MAX as usize)/4 {return Err("SPIR-V input exceeds portable slice limit".into())}\n')+call(12,'crate::bridge::words(words)',how='decode'))
s=body(s,'requires_shader_f16',('' if record else 'if !crate::file::small(self){return self.modules.iter().any(|m|crate::bridge::uses_f16(m))}\n')+call(13,'pack(self)',how='bool'))
s=body(s,'digest',call(14,'pack(self)',how='array') if record else 'crate::file::streamed_digest(35,self)')
s=body(s,'verify',call(15,'pack(self)'))
s=body(s,'feeds',call(16,'[pack(self),pack(fragment)].concat()'))
s=body(s,'pair',call(17,'[pack(&limits),pack(&(targets as u64)),pack(self),pack(&fragment.cloned())].concat()'))
save('vulkan/mod.rs',s)
s=read('verify.rs')
s=s[:s.index('    fn verify(')]+'}\n'+s[s.index('impl BakedMetalVariant'):]
s=body(s,'verify',call(18,'pack(self)','u32::from_le_bytes([expected_target as u8,max_buffers,max_textures,max_samplers])'))
s=body(s,'pack_sizes_buffer','''
let mut out=Vec::new();
for group in self.sizes_buffer_fields.chunks(65536) {
let fields=pack(&group.to_vec());
let slots=crate::bridge::run(19,0,&fields).unwrap();
let sizes=slots.into_iter().map(&mut bound_bytes).collect::<Vec<u64>>();
out.append(&mut unpack(&crate::bridge::run(20,0,&[fields,pack(&sizes)].concat()).unwrap()));
}
out
''')
save('verify.rs',s)
s=read('library.rs')
s=s[:s.index('fn word<')]+s[s.index('pub(crate) fn functions'):]
s=body(s,'functions','''
let b=crate::bridge::run(21,0,library)?;
Ok(b.chunks_exact(9).map(|r|{
 let p=u32::from_le_bytes(r[..4].try_into().unwrap()) as usize;
 let n=u32::from_le_bytes(r[4..8].try_into().unwrap()) as usize;
 let stage=match r[8]{0=>Some(Stages::Vertex),1=>Some(Stages::Fragment),3=>Some(Stages::Compute),_=>None};
 (std::str::from_utf8(&library[p..p+n]).unwrap(),stage)
}).collect())
''')
save('library.rs',s)
s=read('file.rs')
s=body(s,'digest',call(22,'pack(self)',how='array') if record else 'crate::file::streamed_digest(34,self)')
if record: s=body(s,'new',call(23,'pack(&Self{key:ShaderKey([0;32]), vertex_layouts_hash:[0;32], vertex_layouts,abi,reflection,stages,libraries,manifest_sha256:[0;32]})',how='unpack'))
# Only the Rust corruption fixture needs individual write spans. Check that
# the traced fixture's bytes match the K encoder before exposing its spans.
s=s[:s.index('fn ordered(')]+'#[cfg(test)]\n'+s[s.index('fn write('):]
s=s.replace('ordered(entries)?;', 'let expected=encode_metal_manifest(entries)?;').replace('w.elements(entries);','w.elements(entries); assert_eq!(w.bytes,expected);')
s+='''
pub(crate) fn pack<T:Field>(v:&T)->Vec<u8>{let mut w=Writer::default(); v.put(&mut w); w.bytes}
pub(crate) fn unpack<T:Field>(b:&[u8])->T{let mut r=Reader(b);let x=T::get(&mut r).unwrap();assert!(r.0.is_empty());x}
'''
# Build the external oracle's transport from identical declarations. The
# linked library owns all public operations. Private functions are copied
# from the pin below for test-only probes.
transport=s[:s.index('impl BakedMetalVariant {\n    /// Records')].replace(
    'impl BakedMetalVariant {','trait Metadata {fn put_metadata(&self,w:&mut Writer);} impl Metadata for BakedMetalVariant {'
).replace('#[cfg(test)]','')+s[s.index('pub(crate) fn pack'):]
for i,f in enumerate(['metal','vulkan','dxil']):
    path='file.rs' if i==0 else f+'_file.rs'
    if i:
        s=read(path)
        transport+='\n'+s[s.index('tags!' if i==1 else 'fields!'):s.index('fn ordered')]
        s=s[:s.index('fn ordered')]+s[s.index('pub fn encode'):]
    s=body(s,'encode_'+f+'_manifest',call(24+i*2,'pack(&entries.to_vec())',how='result'))
    s=body(s,'decode_'+f+'_manifest',call(25+i*2,'bytes',how='decode'))
    if not record:
        if i==0:
            s=body(s,'new','''
let mut value=Self{key:ShaderKey([0;32]),vertex_layouts_hash:[0;32],
    vertex_layouts,abi,reflection,stages,libraries,manifest_sha256:[0;32]};
if small(&value){
    return unpack(&crate::bridge::run(23,0,&pack(&value)).unwrap());
}
value.key=value.reflection.key;
value.vertex_layouts_hash=streamed_layouts(&value.vertex_layouts);
value.manifest_sha256=streamed_digest(34,&value);
value
''')
            start=s.index('impl BakedMetalVariant {\n    /// Records')
            s=s[:s.index('type Read')]+Path('oracle/adapter/stream.rs').read_text()+Path('oracle/adapter/values.rs').read_text()+Path('oracle/adapter/codec.rs').read_text()+s[start:s.index('pub(crate) fn pack')]
            s=s[:s.index('#[cfg(test)]\nfn write(entries:',s.index('/// Records'))]+s[s.index('pub fn encode_metal_manifest'):]
        else:
            s=s[:s.index('const ')]+s[s.index('pub fn encode'):]
        assert all(needle not in s for needle in ['trait Field','struct Reader','fields!','tags!','put_metadata'])
    (src/path).write_text(s.replace('trait Field:', 'pub(crate) trait Field:').replace('struct Reader','pub(crate) struct Reader').replace('struct Writer','pub(crate) struct Writer'))
(src/'bridge.rs').write_text(Path('oracle/adapter/common.rs').read_text()+Path('oracle/adapter/'+('capture' if record else 'native')+'.rs').read_text()+('' if record else Path('oracle/adapter/chunks.rs').read_text()))
if record:
    # The private digest must also work with intentionally stale key fields.
    digest=read('file.rs').split('pub(crate) fn digest(&self) -> [u8; 32] {')[1].split('\n    }')[0]
    fields=read('file.rs').split('entry_fields!(\n')[1].split('\n);')[0].strip().split(',\n    ')
    transport+='\npub fn metal_digest(v:&BakedMetalVariant)->[u8;32]{'+digest.replace('&self.', '&v.').replace('self.', 'v.').replace('v.put_metadata(&mut w);',''.join('v.'+k+'.put(&mut w);' for k in fields))+'}\n'
    (S/'transport.rs').write_text(transport.replace('//!','//').replace('trait Field:', 'pub(crate) trait Field:'))
    dx=read('dxil.rs')
    (S/'listing.rs').write_text(read('library_tests.rs').split('#[test]')[0])
    (S/'private.rs').write_text(read('library.rs').split('#[cfg(test)]')[0].replace('//!','//')+'\n'+dx[dx.index('const MD5_INIT'):dx.index('fn word(')].replace('#[cfg(test)]',''))
for f in ['tests.rs','file_tests.rs','library_tests.rs','vulkan/tests.rs']:
    assert (src/f).read_text()==read(f)
assert (src/'dxil.rs').read_text().split('mod tests {')[1]==read('dxil.rs').split('mod tests {')[1]
