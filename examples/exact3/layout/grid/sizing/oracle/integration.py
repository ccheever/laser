"""Replace only sizing.rs in the disposable test tree."""
import shutil
from pathlib import Path

def overlay(rust, abi, work):
    dst=work/"overlay"
    shutil.copytree(rust,dst,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
    grid=dst/"layout/grid"
    shutil.copyfile("oracle/adapter/sizing.rs",grid/"src/sizing.rs")
    native=grid/"sizing_bindings"
    native.mkdir()
    (native/"Cargo.toml").write_text('[package]\nname="gd-sizing"\nversion="0.0.1"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    (native/"lib.rs").write_text('#![no_std]\n'+(abi/"sizing.rs").read_text())
    shutil.copyfile(abi/"libgd.a",native/"libgd.a")
    (native/"build.rs").write_text('''fn main() {
    println!("cargo:rerun-if-changed=libgd.a");
    println!("cargo:rustc-link-search=native={}", env!("CARGO_MANIFEST_DIR"));
    println!("cargo:rustc-link-lib=static=gd");
}
''')
    def replace(file,old,new):
        text=file.read_text()
        assert text.count(old)==1
        file.write_text(text.replace(old,new))
    replace(grid/"Cargo.toml","[dependencies]",'[dependencies]\ngd-sizing = { path = "sizing_bindings" }')
    key='name = "exact-layout-grid"\nversion = "0.1.0"\ndependencies = ['
    replace(dst/"Cargo.lock",key,'name = "gd-sizing"\nversion = "0.0.1"\n\n[[package]]\n'+key+'\n "gd-sizing",')
    for crate in ("grid","block"):
        for path in (rust/"layout"/crate/"tests").rglob("*.rs"):
            assert path.read_bytes()==(dst/path.relative_to(rust)).read_bytes()
    return dst
