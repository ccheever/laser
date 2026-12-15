"""Create a detached Cargo workspace. Only replace production bodies in scope."""
from pathlib import Path
import os, shutil
group=Path(os.environ['GROUP'])
reference=Path(os.environ['RUST_TREE'])
root=Path.cwd()/'integrated'
if not root.exists():
    shutil.copytree(reference,root,symlinks=True)
else:
    shutil.copytree(reference/"game/core/src",root/"game/core/src",dirs_exist_ok=True)
src=root/'game/core/src'
here=group/'oracle/adapter'
for file in ['pack.rs','command_value.rs']:
    shutil.copyfile(here/file,src/'authoring'/file)
with (src/'lib.rs').open('a') as f:
    f.write("""
#[allow(unsafe_code, unused_imports, dead_code)]
mod content_k {
    #[link(name = "content",kind="static")]
    extern "C" {}
    include!(env!("CONTENT_ABI"));
}
""")
def replace(file,start,end,body):
    p=src/file
    s=p.read_text()
    i=s.index(start)
    j=s.index(end,i+len(start))
    p.write_text(s[:i]+body+s[j:])

replace('authoring.rs','        /// The numeric leaf','        /// Lists a game','')
replace('content.rs','    let mut h = Hasher::new();','\n}', '    crate::content_k::gc_content_hash(bytes).unwrap()')
for file in (root/'game').rglob('*.rs'):
    if 'tests' in file.parts or file.name.endswith('_tests.rs'):
        assert file.read_bytes()==(reference/file.relative_to(root)).read_bytes()
shutil.copyfile(here/'look_read.rs',src/'look_read.rs')
replace('look_rows.rs','/// Typed values','/// An opaque host',(here/'rows.rs').read_text())
replace('look_rows.rs','impl LookPart {','#[cfg(all(test, debug_assertions))]',(here/'part.rs').read_text())
replace('look_rows.rs','        if let Some(previous)','        self.0.push','')
replace('look_rows.rs','        if let Some(error) = readers.1.take()', '        Ok(readers)',"""
        let ids=readers.0.iter().map(|r|r.0).collect::<Vec<_>>();
        let duplicate=k::gc_content_readers(&ids).unwrap();
        if duplicate!=0 {
            return Err(no::look_type(readers.0[(duplicate>>32) as usize].2, readers.0[duplicate as u32 as usize].2));
        }
""")

def sub(file,a,b,expected=1):
    p=src/file
    s=p.read_text()
    assert s.count(a)==expected, a
    p.write_text(s.replace(a,b))

sub('look_rows.rs',", Option<Fragment>);",");")
sub('content.rs','Hasher, OrderedMap','OrderedMap')
sub('content.rs','Rc<RefCell<OrderedMap<u64, Rc<[u8]>>>>','Rc<RefCell<Source>>')
sub('content.rs','RefCell::new(OrderedMap::new())','RefCell::new(Source::default())')
sub('content.rs','use crate::registry','use crate::content_k as k;\nuse crate::registry')
replace('content.rs','    /// Each digest','    #[cfg(debug_assertions)]\n    #[doc(hidden)]\n    pub fn add_seeded','}\n'+(here/'source.rs').read_text()+'\nimpl Content {\n')
for spaces in [20,16]:
    prefix='.get(&digest)\n'+' '*spaces
    sub('content.rs',prefix+'.cloned()',prefix+'.map(Rc::<[u8]>::from)')
replace('content.rs','        let mut seen = crate::data::OrderedSet','\n    }\n    Ok(())',"""
        let s=source.0.borrow();
        let digests=digests.collect::<Vec<_>>();
        let mut seen=vec![0;s.directory.len()/6];
        if k::gc_content_check_bytes(&s.directory,&digests,&mut seen).unwrap()!=0 {
            return Err(content_limit());
        }
""")
sub('content.rs','let position = self.queued.partition_point(|(tick, _)| *tick <= at);',"""
        let ticks=self.queued.iter().map(|(tick,_)|tick.0).collect::<Vec<_>>();
        let position=k::gc_content_position(&ticks,at.0).unwrap() as usize;""")
sub('content.rs','if !trust && encoded.as_bytes() != &*bytes {','if k::gc_content_canonical(&bytes,encoded.as_bytes(),trust).unwrap()!=0 {')
replace('authoring.rs','            let mut h = Hasher::new();','\n        }',"""
            crate::content_k::gc_authoring_description_digest(&data::encode(self)).unwrap()""")
replace('authoring.rs','            let mut bytes = data::encode(self);','\n        }',"""
            let encoded=data::encode(self);
            let mut bytes=vec![0;encoded.len()+8];
            let n=crate::content_k::gc_authoring_description_export(&encoded,&mut bytes).unwrap();
            assert_eq!(n as usize,bytes.len());
            bytes""")
sub('authoring.rs','Field, Fields, Hasher, Shape','Field, Fields, Shape')
(src/'authoring/projection.rs').write_text((here/'description.rs').read_text()+(here/'encode.rs').read_text())
sub('authoring.rs','mod command_value;', 'mod command_value;\nmod projection;')
sub('authoring.rs','&data::encode(self)).unwrap()', '&self.content_encoding(true)).unwrap()')
sub('authoring.rs','let encoded=data::encode(self);','let encoded=self.content_encoding(true);')
replace('authoring.rs','            let mut d = self.clone();','\n        }',"""
            crate::content_k::gc_authoring_description_digest(&self.content_encoding(false)).unwrap()""")
