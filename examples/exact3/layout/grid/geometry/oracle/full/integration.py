import shutil
def bind(dst,abi):
    grid=dst/'layout/grid'
    # A separate generated crate keeps forbid(unsafe_code) on the grid adapter.
    native = grid/'bindings'
    native.mkdir(exist_ok=True)
    (native/'Cargo.toml').write_text('[package]\nname="gd-native"\nversion="0.0.1"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    (native/'lib.rs').write_text('#![no_std]\n'+(abi/'geometry.rs').read_text())
    shutil.copyfile(abi/'libgd.a',native/'libgd.a')
    (native/'build.rs').write_text('''fn main() {
    println!("cargo:rerun-if-changed=libgd.a");
    println!("cargo:rustc-link-search=native={}", env!("CARGO_MANIFEST_DIR"));
    println!("cargo:rustc-link-lib=static=gd");
}
''')
    def replace(path,old,new):
        text = (dst/path).read_text()
        assert text.count(old)==1
        (dst/path).write_text(text.replace(old,new))
    replace('layout/grid/Cargo.toml','[dependencies]', '[dependencies]\ngd-native = { path = "bindings" }')
    key = 'name = "exact-layout-grid"\nversion = "0.1.0"\ndependencies = ['
    replace('Cargo.lock',key,'name = "gd-native"\nversion = "0.0.1"\n\n[[package]]\n'+key+'\n "gd-native",')
    return dst
