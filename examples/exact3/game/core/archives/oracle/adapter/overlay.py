"""Install only interface bindings in an isolated copy. Keep every test unchanged."""
import os, shutil
from pathlib import Path
src=Path(os.environ['RUST_TREE'])
here=Path(__file__).parent
tree=Path('integrated')
if not tree.exists(): shutil.copytree(src,tree,symlinks=True)
core=tree/'game/core/src'
save=core/'save'
lib=core/'lib.rs'
lib.write_text((src/'game/core/src/lib.rs').read_text()+'''
#[allow(unsafe_code, unused_imports, dead_code)]
mod gc {
    #[link(name = "archive", kind = "static")]
    extern "C" {}
    include!(env!("GC_ABI"));
}
''')
(save/'frozen').mkdir(exist_ok=True)
for f in ['worker','compact']:
    shutil.copyfile(here/(f+'.rs'),save/'frozen'/(f+'.rs'))
shutil.copyfile(here/'frozen.rs',save/'frozen.rs')
for test in (tree/'game').rglob('*.rs'):
    if 'tests' in test.parts:
        assert test.read_bytes()==(src/test.relative_to(tree)).read_bytes()
