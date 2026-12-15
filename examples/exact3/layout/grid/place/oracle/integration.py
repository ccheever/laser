"""Install only generated bindings and forwarding code in a scratch overlay."""
import shutil
from pathlib import Path

def overlay(rust, abi, work, files):
    dst = work/'overlay'
    shutil.copytree(rust, dst, symlinks=True, ignore=shutil.ignore_patterns(".git","target"))
    grid = dst/'layout/grid'
    for name in files:
        dest=grid/'src'/name
        original=dest.read_text()
        tests=original[original.index('#[cfg(test)]'):] if '#[cfg(test)]' in original else ''
        dest.write_text((Path('oracle/adapter')/name).read_text()+'\n'+tests)
        assert dest.read_text().endswith(tests)
    for crate in ('layout/grid','layout/block'):
        for path in (rust/crate/'tests').rglob('*.rs'):
            assert path.read_bytes()==(dst/path.relative_to(rust)).read_bytes()
    # A separate generated crate keeps forbid(unsafe_code) on the grid adapter.
    native = grid/'bindings'
    native.mkdir(exist_ok=True)
    (native/'Cargo.toml').write_text('[package]\nname="gd-place"\nversion="0.0.1"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    (native/'lib.rs').write_text('#![no_std]\n'+(abi/'place.rs').read_text())
    shutil.copyfile(abi/'libplace.a',native/'libplace.a')
    (native/'build.rs').write_text('''fn main() {
    println!("cargo:rerun-if-env-changed=GD_PLACE_RUN");
    println!("cargo:rerun-if-changed=libplace.a");
    println!("cargo:rustc-link-search=native={}", env!("CARGO_MANIFEST_DIR"));
    println!("cargo:rustc-link-lib=static=place");
}
''')
    def replace(path,old,new):
        text = (rust/path).read_text()
        assert text.count(old)==1
        (dst/path).write_text(text.replace(old,new))
    replace('layout/grid/Cargo.toml','[dependencies]', '[dependencies]\ngd-place = { path = "bindings" }')
    key = 'name = "exact-layout-grid"\nversion = "0.1.0"\ndependencies = ['
    replace('Cargo.lock',key,'name = "gd-place"\nversion = "0.0.1"\n\n[[package]]\n'+key+'\n "gd-place",')
    if 'placement.rs' in files:
        # Keep coverage in its K owner. Change only the view type and its
        # construction and read sites in the two scratch consumers.
        replace('layout/grid/src/lib.rs','.map(|_| BTreeMap::new())','.map(|_| placement.coverage_view(axis))')
        sizing=grid/'src/sizing.rs'
        text=sizing.read_text()
        for old,new in [('use alloc::collections::BTreeMap;', ''),
                        ('Option<&BTreeMap<i64, i64>>','Option<&crate::placement::Coverage>'),
                        ('coverage.get(&index).copied().unwrap_or_default()', 'coverage.read(index)')]:
            assert text.count(old)==1,old
            text=text.replace(old,new)
        sizing.write_text(text)
    return dst
