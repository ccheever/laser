"""Install generated FFI as a separate crate, keeping web's forbid(unsafe_code)."""
from pathlib import Path
import shutil

def install(tree, abi):
    src = tree/'web/src'
    package = tree/'web/records-k'
    package.mkdir()
    (package/'Cargo.toml').write_text('''[package]
name = "web-records-k"
version = "0.0.0"
edition = "2021"
[lib]
path = "lib.rs"
''')
    shutil.copy(abi/'records.rs',package/'lib.rs')
    shutil.copy(abi.parent/'librecords.a',package/'librecords.a')
    (package/'build.rs').write_text('''fn main() {
    println!("cargo:rerun-if-changed=librecords.a");
    println!("cargo:rustc-link-search=native={}",env!("CARGO_MANIFEST_DIR"));
    println!("cargo:rustc-link-lib=static=records");
}
''')
    manifest = tree/'web/Cargo.toml'
    manifest.write_text(manifest.read_text().replace('[dependencies]', '[dependencies]\nweb-records-k = { path = "records-k" }'))
    lock = tree/'Cargo.lock'
    s = lock.read_text()
    i = s.index('dependencies = [',s.index('name = "exact-static-web"'))+len('dependencies = [')
    lock.write_text(s[:i]+'\n "web-records-k",'+s[i:]+'\n[[package]]\nname = "web-records-k"\nversion = "0.0.0"\n')
