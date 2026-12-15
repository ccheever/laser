"""Build a disposable adapter workspace. Rust test files are copied verbatim."""
import os
from pathlib import Path
import shutil
s=Path(os.environ['S'])
root=s/'integrated'
for name in ['model','explore']:
    shutil.copytree(Path(os.environ['R']).parent/name,root/name,dirs_exist_ok=True)
(root/'Cargo.toml').write_text('[workspace]\nresolver="3"\nmembers=["model","explore","model-k"]\n')
ffi=root/'model-k'
ffi.mkdir(exist_ok=True)
(ffi/'Cargo.toml').write_text('[package]\nname="model-k"\nversion="0.1.0"\nedition="2024"\n[lib]\npath="model.rs"\n')
shutil.copy(s/'abi/model.rs',ffi/"model.rs")
shutil.copy(s/'packabi/packed.rs',ffi/'bridge.rs')
shutil.copy(s/'faultabi/faults.rs',ffi/'faulty.rs')
with (ffi/'model.rs').open('a') as f:
    f.write('\npub mod bridge;\npub use bridge::model_encode;\npub mod faulty;\n')
src=root/'model/src'
manifest=src.parent/'Cargo.toml'
manifest.write_text(manifest.read_text().replace('[dependencies]','[dependencies]\nmodel-k = { path = "../model-k" }'))
engine=src/'engine.rs'
orig=engine.read_text().replace('    collections::{BTreeMap, VecDeque},\n','')
adapter=Path('oracle/adapter/engine.rs').read_text()
decoder=Path('oracle/subject.rs').read_text()
decoder=decoder[decoder.index('fn read<'):decoder.index('struct Subject')]
engine.write_text(orig[:orig.index('macro_rules! faulty')]+orig[orig.index('/// The complete declared'):orig.index('/// All mutable')]+
    'use model_k::model_run;\n'+decoder+adapter)
for f in src.glob('tests*.rs'):
    assert f.read_bytes()==(Path(os.environ['R'])/'src'/f.name).read_bytes()
for f in (root/'explore/src').glob('*.rs'):
    assert f.read_bytes()==(Path(os.environ['R']).parent/'explore/src'/f.name).read_bytes()
# K supplies all codecs. The Rust types remain the adapter ABI.
manifest.write_text(manifest.read_text().split('serde =')[0]+'\n[lints.rust]\nunexpected_cfgs = { level = "warn", check-cfg = [\'cfg(exact_core_no_std)\'] }\n')
(src/'checkpoint.rs').write_text('')
record=src/'record.rs'
r=record.read_text()
record.write_text('use crate::*;\n'+r[r.index('#[derive'):r.index('impl Record')]+r[r.index('#[derive',r.index('impl Record')):r.index('struct Tokens')])
shutil.copy('oracle/adapter/wire.rs',src)
lib=src/'lib.rs'
lib.write_text(lib.read_text().replace('mod checkpoint;','mod wire;\npub use wire::*;'))
fixtures=src/'fixtures.rs'
r=fixtures.read_text().replace('String, vec, vec::Vec','String, vec::Vec')
fixtures.write_text(r[:r.index('    pub fn from_id')]+'}\n'+Path('oracle/adapter/fixture.rs').read_text())
r=engine.read_text()
r=r.replace('fn run(data: &str, mode: u32, press: u32, session: u64) -> String {','''pub(crate) fn run(data:&str,mode:u32,press:u32,session:u64)->String {
    try_run(data,mode,press,session).unwrap()
}
pub(crate) fn try_run(data:&str,mode:u32,press:u32,session:u64)->Result<String,String>{''')
r=r.replace('assert_eq!(r >> 32, 0, "{s} {data}");\n        return s.to_owned();','return if r>>32==0{Ok(s.to_owned())}else{Err(s.to_owned())};')
engine.write_text(r)
protocol=src/'protocol.rs'
r=protocol.read_text().replace(', serde::Serialize, serde::Deserialize','')
assert 'serde' not in r
r=r[:r.index('    /// Derives a nested')]+Path('oracle/adapter/instance.rs').read_text()+r[r.index('\n}',r.index('pub fn reload_compatible_with_slots')):]
r=r.replace("    state: &'a State,","    pub(crate) state: &'a State,").replace("    read: State,","    pub(crate) read: State,")
r=r[:r.index('        let value = self.state')]+'''        let mut m=crate::wire::Rows::new();
        m.state(25,self.state);
        m[43]=key as u64;
        m.encode(26);
        self.read.extend(m.get_state(46));
        m[44] as i64
'''+r[r.index('    }',r.index('        let value = self.state')):]
r=r[:r.index('    pub const fn delivered')]+'''    pub fn delivered(self)->bool{model_k::model_delivered(self as u32).unwrap()}
    pub fn fix(self)->&'static str{
        let text=crate::engine::run("",6,self as u32,0);
        FIXES.split('|').find(|s| *s==text).unwrap()
    }
'''+r[r.index('\n}',r.index('    pub fn fix')):]
r=r.replace('if matches!(self.kind, Kind::Durable(_)) {','''let mut m=crate::wire::Rows::new();
        m.intent(43,&Intent { owner:self.owner,kind:self.kind,handler:0,
            ordering:Ordering::Independent,source:crate::fixtures::SOURCE });
        m.encode(28);
        if m[44]!=0 {''')
fixes=Path('tags.lsrk').read_text().split('MODEL_FIXES: Slice[u8]=b')[1].splitlines()[0]
protocol.write_text(r+'\nconst FIXES:&str='+fixes+';\n')
