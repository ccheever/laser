"""Install native K bindings in a scratch copy. Never edit the reference or tests."""
from pathlib import Path
import os
import shutil

here=Path(__file__).resolve().parent
tree=Path(os.environ['RUST_TREE'])
root=Path.cwd()/'integration'
if root.exists():
    assert (root/".tools-copy").is_file()
    shutil.rmtree(root)
shutil.copytree(tree, root, symlinks=True)
(root/".tools-copy").touch()
src=root/'game/core/src'


def source(name):
    return (tree/'game/core/src'/name).read_text()


def body(name):
    return (here/(name+'.rs')).read_text()


def replace(s, start, end, text):
    i=s.index(start)
    return s[:i]+text+s[s.index(end,i):]


(src/'lib.rs').write_text(source('lib.rs')+'''
#[allow(unsafe_code, unused_imports, dead_code)]
mod tools_k {
    #[link(name = "tools", kind="static")]
    extern "C" {}
    include!(env!("TOOLS_ABI"));
}
''')
for name in ['why','order']:
    s=source(name+'.rs')
    (src/(name+'.rs')).write_text(s[:s.index('impl ')] + body(name))
diff=replace(source('diff.rs'),'        const SIDE:', '    }\n\n    /// The difference in words', body('clip'))
(src/'diff.rs').write_text(diff.replace('DecodeError, Reader, Shape', 'DecodeError, Shape').replace('LoadError, Parsed','LoadError'))
for crate in ("core","scenario"):
    for path in (tree/"game"/crate/"tests").rglob("*"):
        if path.is_file(): assert (root/path.relative_to(tree)).read_bytes()==path.read_bytes()
# Location::caller in after_present observes this file, unlike user
# sites passed in by Store. Keep the original file, line and column.
warning=source('warn.rs')
site='std::panic::Location::caller()'
assert warning.count(site)==body('warn').count(site)==1
before=warning.split(site)[0]
prefix=warning.split('fn note(')[0]+'fn presentation_site() -> At {\n'
prefix+='\n'*(before.count('\n')-prefix.count('\n'))+before.rsplit('\n',1)[1]
assert prefix.count('\n')==before.count('\n')
(src/'warn.rs').write_text(prefix+site+'\n}\n'+body('warn').replace(site,'presentation_site()'))
watch=source('watch.rs').replace('Vec<crate::warn::Warning>','crate::warn::Sites').replace('streaks: Vec<bool>', 'streaks: Vec<u8>')
(src/'watch.rs').write_text(watch)
lib=src/'lib.rs'
lib.write_text(lib.read_text().rstrip()[:-1]+body('labels')+'\n}\n')
watch=watch.split('    struct Watch {')[0]+body('watch')
watch=watch.replace('watches: Vec<Watch>,','watches: Vec<Watch>,\n        rows: Vec<u64>, owners: Vec<ffi::GcToolsSubscription>,')
watch=watch.replace('use crate::data::{Reader, Shape};','')
watch=watch.replace('self.tools.began = crate::engine::marks(&self.world, &self.world.key).revision();',
    'self.tools.began = crate::Revision(crate::tools_k::ffi::gc_tools_began(self.tools.began.0,crate::engine::marks(&self.world,&self.world.key).revision().0,false).unwrap());')
(src/'watch.rs').write_text(watch)
diff=(diff[:diff.index('    /// The difference in words')]+body('describe')+
      body('diff')+
      diff[diff.index('/// Where two saves'):diff.index('fn charge(')])
diff=replace(diff,'            let (_, _, diff, _) = paged.iter()', '            let found = self.world.resources.retained_difference(', """
            let at = binding(paged.iter().map(|(key,..)|*key),id)?;
            let (_,_,diff,_) = &paged[at];
            let slot = binding(self.world.schema.resources.iter().map(|r|r.id),id)?;
            let other_slot = binding(other.world.schema.resources.iter().map(|r|r.id),id)?;
""")
(src/'diff.rs').write_text(diff.replace('DecodeError, Reader, Shape', 'DecodeError, Shape').replace('LoadError, Parsed','LoadError'))

# Negative controls use these same generated Rust bindings. A selected
# binding returns an error before its native call. No test source changes.
import re
bindings=Path('abi/tools.rs').read_text()
calls=set(re.findall(r'ffi::(gc_\w+)\(',''.join(p.read_text() for p in (src/f'{name}.rs' for name in ('diff','why','order','watch','warn')))))
assert calls and all(bindings.count(f'pub fn {name}(')==1 for name in calls)
for name in sorted(calls):
    pos=bindings.index('{',bindings.index(f'pub fn {name}('))+1
    bindings=bindings[:pos]+'''
    if let Some(skip)=std::env::var_os("GC_TOOLS_SKIP") {
        if skip=="NAME" {
            eprintln!("omitted NAME");
            return Err(LaserError::ContractViolation);
        }

    }
'''.replace('NAME',name)+bindings[pos:]
Path('entries').write_text(''.join(n+'\n' for n in sorted(calls)))
for name in sorted(calls):
    pos=bindings.index('    Ok(',bindings.index('pub fn '+name+'('))
    bindings=bindings[:pos]+('    if std::env::var_os("GC_TOOLS_SKIP").is_some_and(|v|v=="trace"){eprintln!("entered '+name+'");}\n')+bindings[pos:]
Path('bridge.rs').write_text(bindings)
