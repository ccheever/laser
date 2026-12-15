"""Create a detached Cargo workspace. Only replace production bodies in scope."""
from pathlib import Path
import os, shutil
group=Path(os.environ['GROUP'])
reference=Path(os.environ['RUST_TREE'])
root=Path.cwd()/'integrated'
shutil.copytree(reference,root,symlinks=True)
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
