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
original=(src/'game/core/src/save/autosave.rs').read_text()
error=original[original.index('/// Why an incremental'):original.index('fn validate_prefix')]
error=error[:error.index('impl fmt::Display')]+error[error.index('impl std::error::Error'):]
stats=original[original.index('/// Measured counters'):original.index('/// Hostless')]
(save/'autosave.rs').write_text((here/'tracker.rs').read_text()+'\n'+error+stats)
for f in ['reader','capture','format']:
    shutil.copyfile(here/(f+'.rs'),save/'autosave'/(f+'.rs'))
path='game/core/src/save/autosave/assemble.rs'
test=(src/path).read_text().split('#[cfg(test)]',1)[1]
(tree/path).write_text((here/'assemble.rs').read_text()+'\n#[cfg(test)]'+test)
