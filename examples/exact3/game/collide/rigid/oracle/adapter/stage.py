"""Recreate the ABI surface and keep every original test in a private workspace."""
import os,re,shutil
from pathlib import Path
here=Path(__file__).resolve().parent
s=Path(os.environ['S'])
base=Path(os.environ['RUST_TREE'])
root=s/'overlay'
# Rebuild from the selected pin, even if the scratch tree was used before.
if root.exists():shutil.rmtree(root)
root.mkdir()
for f in base.iterdir():
    if f.name in ['game','android','apple','.git','target']:continue
    if not (root/f.name).is_symlink(): (root/f.name).symlink_to(f)
for sub in ['game','android/shell','apple/world']:
    if not (root/sub).exists():shutil.copytree(base/sub,root/sub,symlinks=True,ignore=shutil.ignore_patterns('target'))
pkg=Path('game/collide/rigid')
src=base/pkg/'src'
dest=root/pkg/'src'
# Only declarations cross the boundary. Keep Data layout and Rust trait names.
declarations=[]
tests=[]
for file in sorted(src.glob('*.rs')):
    text=file.read_text()
    if '#[cfg(test)]' in text:
        text,tail=text.split('#[cfg(test)]',1)
        tests.append('#[cfg(test)] mod '+file.stem+' {use super::*;\n#[cfg(test)]'+tail+'\n}')
    text=re.sub(r'^\s*//.*$','',text,flags=re.M)
    text=re.sub(r'^\s*\n','',text,flags=re.M)
    for hit in re.finditer(r'^(?:#\[.*?\]\n)*(?:pub )?(?:trait|enum|struct) (\w+)[^\n]*(?:;\n|\n[\s\S]*?^}\n)',text,re.M):
        if hit[1] in ['Frame','Tile','Facets','Solid','PartGeometry','Turn']:continue
        declarations.append(hit[0].split("impl Faults")[0])
out='''#![allow(dead_code,unused_imports)]
use exact_game_core::{Data,Entity,PagedMap,data::Shared,math::{Pose,Vec3,Quat}};
use exact_game_tiles::{Layer,Cell};
pub use exact_game_collide::Part;
pub use exact_game_spatial::Aabb as Window;
mod k {include!(concat!(env!("S"),"/abi/rigid.rs"));}
'''
out+='\n'.join(declarations+tests)
out+='\n'.join(p.read_text() for p in sorted(here.glob('*.rs')))
(dest/'lib.rs').write_text(out)
(dest.parent/'build.rs').write_text('''fn main(){
let s=std::env::var("S").unwrap();
println!("cargo:rustc-link-search=native={s}");
println!("cargo:rustc-link-lib=static=rigid");
println!("cargo:rustc-link-lib=m");
println!("cargo:rerun-if-changed={s}/librigid.a");
}''')
