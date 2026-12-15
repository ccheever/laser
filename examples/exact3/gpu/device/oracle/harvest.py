"""Instrument a disposable build for input extraction only. Test files unchanged."""
from pathlib import Path
import os,shutil,subprocess
root=Path(os.environ['R'])
s=Path(os.environ['S'])
work=s/'capture'
d=work/'device'
shutil.copytree(root,d,dirs_exist_ok=True)
for path in ('ring','wgpu'):
    if not (work/path).exists(): (work/path).symlink_to(root.parent/path)
def replace(file,a,b):
    f=d/'src'/file
    text=f.read_text()
    assert text.count(a)==1,(file,a)
    f.write_text(text.replace(a,b))
def enter(file,fn,code):
    f=d/'src'/file
    text=f.read_text()
    at=text.index('{',text.index('fn '+fn+'('))+1
    f.write_text(text[:at]+'\n'+code+'\n'+text[at:])
# The trace contains recorded frames committed into the base of each validation.
# The only edits are probes in a separate test build. Reference answers are
# calculated later with the original library. Avoid tracing the tests' fake faults.
replace('validate/table.rs','pub struct ResourceTable {','pub struct ResourceTable { pub(super) history: Vec<Vec<u8>>,')
replace('validate/table.rs','surfaces: BTreeSet::new(),','surfaces: BTreeSet::new(), history: vec![],')
replace('validate/table.rs','pub struct ResourceChanges {','pub struct ResourceChanges { pub(super) input: Vec<u8>,')
replace('validate.rs','changes: ResourceChanges {','changes: ResourceChanges { input: encode(frame),')
# Add a default input only to the fixture's hand-constructed empty private view.
replace('validation_tests.rs','changes: ResourceChanges {','changes: ResourceChanges { input: vec![],')
enter('validate/table.rs','commit','self.history.push(changes.input);')
enter('validate/table.rs','reset','self.history.clear();')
replace('validate.rs','    let view = TableView {','''
    if V::RUNS {
        let mut b=Vec::new();
        let a=table.adapter.as_ref();
        for v in [table.generation,table.capabilities.0,u32::from(a.is_some()),
            a.map_or(0,|x|x.backend),a.map_or(0,|x|x.vendor),a.map_or(0,|x|x.device),
            table.surfaces.len() as u32] {b.extend(v.to_le_bytes());}
        for v in &table.surfaces { b.extend(v.0.to_le_bytes()); }
        b.extend((table.history.len() as u32).to_le_bytes());
        for v in table.history.iter().chain([&encode(frame)]) {
            b.extend((v.len() as u32).to_le_bytes());
            b.extend(v);
        }
        crate::trace(3,&b);
    }
    let view = TableView {''')
for i,(file,fn) in enumerate([('wire.rs','decode'),('wire.rs','decode_live'),('replies.rs','decode_replies')]):
    enter(file,fn,f'crate::trace({i},bytes);')
enter('lifecycle.rs','apply','''
    let (tag,w,h,s)=match event{
        Event::Attach(z,s)=>(0u32,z.width,z.height,s.0),
        Event::Resize(z,s)=>(1,z.width,z.height,s.0),
        e=>([Event::Rest,Event::Wake,Event::Hide,Event::Show,Event::Interrupt,
          Event::Restore,Event::Lose,Event::Recover,Event::Capture,Event::Detach]
          .iter().position(|v|*v==e).unwrap() as u32+2,0,0,0)
    };
    let a=self.state;
    let (z,q)=a.attached.unwrap_or((Size{width:0,height:0},Scalar(0)));
    let bits=a.attached.is_some() as u32+2*a.resting as u32+4*a.hidden as u32+8*a.interrupted as u32+16*a.lost as u32;
    crate::trace(4,&[bits,z.width,z.height,q.0,self.generation,tag,w,h,s].map(u32::to_le_bytes).concat());''')
with (d/'src/lib.rs').open('a') as f:
    f.write('''
fn trace(kind:u8,b:&[u8]) {
    use std::{io::Write,fs::OpenOptions};
    let t=std::thread::current();
    let name=t.name().unwrap_or("unnamed");
    let mut f=OpenOptions::new().create(true).append(true)
        .open(concat!(env!("S"),"/inputs")).unwrap();
    let mut record=vec![kind,name.len() as u8];
    record.extend(name.as_bytes());
    record.extend((b.len() as u32).to_le_bytes());
    record.extend(b);
    f.write_all(&record).unwrap();
}
''')
# The native example sets (Wire::examples_for, crate-private) are only
# reachable from inside the crate. One added test writes them, encoded one
# command per frame or one reply per batch, as K regenerates them.
with (d/'src/lib.rs').open('a') as f:
    f.write('''
#[cfg(test)]
#[test]
fn zz_native_example_sets() {
    use wire::Wire;
    let mut out = vec![];
    let mut put = |items: Vec<Vec<u8>>| {
        out.extend((items.len() as u32).to_le_bytes());
        for b in items {
            out.extend((b.len() as u32).to_le_bytes());
            out.extend(b);
        }
    };
    put(Command::examples_for(false).into_iter()
        .map(|c| encode(&Frame { commands: vec![c], bytes: vec![0, 1, 255] })).collect());
    for browser in [false, true] {
        put(Reply::examples_for(browser).into_iter().map(|r| encode_replies(&[r])).collect());
    }
    std::fs::write(concat!(env!("S"), "/native-examples"), out).unwrap();
}
''')
(s/'inputs').write_bytes(b'')
env=dict(os.environ,CARGO_MANIFEST_DIR=str(root))
def run(*cmd):subprocess.run(cmd,cwd=d,check=True,env=env)
def rustc(*cmd):run('rustc','--edition=2024','-C','opt-level=1','-C','debug-assertions=yes',*cmd)
rustc('--crate-type=rlib','--crate-name=exact_gpu_device','src/lib.rs','-o','libcapture.rlib')
rustc('--test','src/lib.rs','-o','libtest')
run('./libtest','--test-threads=1')
for f in sorted((d/'tests').glob('*.rs')):
    rustc('--test',str(f),'--extern','exact_gpu_device=libcapture.rlib','-o','integration')
    run('./integration','--test-threads=1')
