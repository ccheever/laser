"""Install only generated bindings and forwarding code in a scratch overlay."""
import shutil
from pathlib import Path

def overlay(rust, abi, work, files):
    dst = work/'overlay'
    shutil.copytree(rust, dst, symlinks=True, ignore=shutil.ignore_patterns(".git","target"))
    grid = dst/'layout/grid'
    for name in files:
        if name=="placement.rs": continue  # install() also links the session module.
        dest=grid/'src'/name
        original=dest.read_text()
        tests=original[original.index('#[cfg(test)]'):] if '#[cfg(test)]' in original else ''
        dest.write_text((Path('oracle/adapter')/name).read_text()+'\n'+tests)
        assert dest.read_text().endswith(tests)
    from install import install
    install(grid,"gd_place")
    for crate in ('layout/grid','layout/block'):
        for path in (rust/crate/'tests').rglob('*.rs'):
            assert path.read_bytes()==(dst/path.relative_to(rust)).read_bytes()
    # A separate generated crate keeps forbid(unsafe_code) on the grid adapter.
    native = grid/'bindings'
    native.mkdir(exist_ok=True)
    (native/'Cargo.toml').write_text('[package]\nname="gd-place"\nversion="0.0.1"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    (native/'lib.rs').write_text('#![no_std]\n'+(abi/'place.rs').read_text()+'\npub mod cells;\n')
    for name in ('libplace.a','cells.rs','libcells.a'):
        shutil.copyfile(abi/name,native/name)
    (native/'build.rs').write_text('''fn main() {
    println!("cargo:rerun-if-changed=libplace.a");
    println!("cargo:rustc-link-search=native={}", env!("CARGO_MANIFEST_DIR"));
    println!("cargo:rustc-link-lib=static=place");
    println!("cargo:rustc-link-lib=static=cells");
}
''')
    def replace(path,old,new):
        text = (rust/path).read_text()
        assert text.count(old)==1
        (dst/path).write_text(text.replace(old,new))
    replace('layout/grid/Cargo.toml','[dependencies]', '[dependencies]\ngd-place = { path = "bindings" }')
    key = 'name = "exact-layout-grid"\nversion = "0.1.0"\ndependencies = ['
    replace('Cargo.lock',key,'name = "gd-place"\nversion = "0.0.1"\n\n[[package]]\n'+key+'\n "gd-place",')
    return dst
