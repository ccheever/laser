"""Build only inside a scratch workspace. Never edit the Rust checkout."""
from pathlib import Path
import os
import shutil

rust = Path(os.environ['RUST_TREE']).resolve()
work = Path(os.environ['K_DIR']).resolve()
copy = work/'workspace'
copy.mkdir(parents=True, exist_ok=True)
for src in rust.iterdir():
    if src.name.startswith('.') or src.name in ['explore-engine', 'target']:
        continue
    dest = copy/src.name
    if dest.is_symlink() and dest.resolve() != src.resolve():
        dest.unlink()
    if not dest.exists():
        dest.symlink_to(src)
crate = copy/'explore-engine'
if crate.exists():
    assert not crate.is_symlink()
    shutil.rmtree(crate)
shutil.copytree(rust/'explore-engine', crate)
for f in Path(__file__).parent.glob('*.rs'):
    shutil.copyfile(f, crate/'src'/f.name)
for pattern in ['src/tests*.rs', 'src/tests/**/*.rs', 'tests/**/*']:
    for f in (rust/'explore-engine').glob(pattern):
        if f.is_file():
            assert f.read_bytes() == (crate/f.relative_to(rust/'explore-engine')).read_bytes()

(crate/'build.rs').write_text('''fn main(){
    println!("cargo:rerun-if-env-changed=K_DIR");
    let dir=std::env::var("K_DIR").unwrap();
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static=ee");
    println!("cargo:rerun-if-changed={dir}/libee.a");
}''')
