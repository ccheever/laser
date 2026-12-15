"""Build a shadow workspace containing the same tests and a replaceable camera crate."""
import os,shutil,sys,re
from pathlib import Path
src=Path(os.environ['RUST_TREE']).resolve()
w=Path(sys.argv[1]).resolve()
dest=w/'overlay'
dest.mkdir(exist_ok=True)
for path in src.iterdir():
    if path.name.startswith('.') or path.name in ('game','target'): continue
    link=dest/path.name
    if not link.exists(): link.symlink_to(path)
game=dest/'game'
if not game.exists():
    shutil.copytree(src/'game',game,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
cam=game/'camera'
ref=src/'game/camera/src'
adapter=Path('oracle/adapter')
for path in (cam/'src').glob('*.rs'):
    if path.name!='reframing_tests.rs': path.unlink()
def read(name): return (ref/(name+'.rs')).read_text()
lib=read('lib')
header=lib[:lib.index('#![forbid')]
fault=lib[lib.index('/// Seeded faults'):lib.index('#[derive(Clone)]\npub(crate) struct Hook')]
(cam/'src/lib.rs').write_text(header+(adapter/'lib.rs').read_text()+fault)
for name in ['math','frame','refusal']:
    text=read(name)
    tests=text[text.rindex('\n#[cfg(',0,text.index('mod tests {')):]
    (cam/'src'/(name+'.rs')).write_text((adapter/(name+'.rs')).read_text()+tests)
for name in ['driver','rigs']:
    shutil.copy(adapter/(name+'.rs'),cam/'src')
shutil.copy('oracle/pack.rs',cam/'src')
shutil.copy(w/'abi/camera.rs',cam/'src/abi.rs')
(cam/'build.rs').write_text('''fn main() {
    println!("cargo:rustc-link-search=native={}",env!("CAM_LIB"));
    println!("cargo:rustc-link-lib=static=camera");
    println!("cargo:rerun-if-changed={}/libcamera.a",env!("CAM_LIB"));
}''')
