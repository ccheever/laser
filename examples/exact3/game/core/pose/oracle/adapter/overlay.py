"""Generate static Rust marker impls from K's frozen column declarations."""
from pathlib import Path
import os, shutil
out=Path.cwd()
here=Path(__file__).resolve().parent
rust=Path(os.environ['RUST_TREE'])
dest=out/'integrated'
shutil.copytree(rust,dest,symlinks=True)
src=dest/'game/core/src'
shutil.copyfile(here/'affine.rs',src/'hier/affine.rs')
code=(here/'pose.rs').read_text()
groups={1:[],2:[],3:[]}
for index,line in enumerate(Path('columns').read_text().splitlines()):
    name,group=line.split()
    assert name in ['Transform','Links','WorldPose','WorldMatrix','InHierarchy']
    groups[int(group)].append(name)
assert sum(map(len,groups.values()))==5
code+='''

#[allow(non_local_definitions)]
const TYPED_LIST: fn() -> &'static crate::List = {
components! {
'''
for i,name in enumerate(['saved','engine_saved','engine'],1):
    code+=f"    {name}: [{', '.join(groups[i])}],\n"
(src/'pose.rs').write_text(code+'}\nlist\n};\n')
with (src/'lib.rs').open('a') as f:
    f.write('''
#[allow(unsafe_code, unused_imports, dead_code)]
mod gc {
    #[link(name = "pose", kind = "static")]
    extern "C" {}
    include!(env!("POSE_ABI"));
}
''')
for path in (rust/'game').rglob('*.rs'):
    if path.relative_to(rust).as_posix() not in ('game/core/src/pose.rs','game/core/src/hier/affine.rs','game/core/src/lib.rs'):
        assert path.read_bytes()==(dest/path.relative_to(rust)).read_bytes()
