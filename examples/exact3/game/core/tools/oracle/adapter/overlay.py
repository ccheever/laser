"""Install native K bindings in a scratch copy. Never edit the reference or tests."""
from pathlib import Path
import os
import shutil

here=Path(__file__).resolve().parent
tree=Path(os.environ['RUST_TREE'])
root=Path.cwd()/'integration'
if not root.exists():
    shutil.copytree(tree, root, symlinks=True)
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
(src/'diff.rs').write_text(diff)
for path in (tree/'game/core/tests').rglob('*.rs'):
    assert (root/path.relative_to(tree)).read_bytes()==path.read_bytes()
