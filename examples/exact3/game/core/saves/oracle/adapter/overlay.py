from pathlib import Path
import os
import shutil
import sys

here = Path(__file__).parent
root = Path(sys.argv[1]) / 'integrated'
reference = Path(os.environ['RUST_TREE'])
if not root.exists():
    shutil.copytree(reference, root, symlinks=True)
src = root / 'game/core/src'
stock = reference / 'game/core/src'
lib = (stock/'lib.rs').read_text() + '''
#[allow(unsafe_code, unused_imports, dead_code)]
mod ks {
    #[link(name = "saves", kind = "static")]
    extern "C" {}
    include!(env!("SAVES_ABI"));
}
'''
(src/'lib.rs').write_text(lib)
s = (stock/'save.rs').read_text()
a = s.index('    #[inline(never)]\n    fn read_entries_counted')
b = s.index('    #[inline(never)]\n    pub fn read(', a)
c = s.index('    fn read_counted', b)
d = s.index('\n}', c)
s = s[:a]+s[b:c]+(here/'parse.rs').read_text()+s[d:]
(src/'save.rs').write_text(s)
for file in (root/'game').rglob('*.rs'):
    if 'tests' in file.parts or file.name.endswith('_tests.rs'):
        assert file.read_bytes() == (reference/file.relative_to(root)).read_bytes()
from routes import routes, adopt
for name, rewrite in [('migration', routes), ('adopt', adopt)]:
    path = 'save/'+name+'.rs'
    (src/path).write_text(rewrite((stock/path).read_text()))
