import hashlib, shutil
def link(crate, work, bindings):
    archive=work/'libworld.a'
    tag='aw_'+hashlib.sha256(archive.read_bytes()).hexdigest()[:16]
    shutil.copyfile(archive,crate/('lib'+tag+'.a'))
    bindings.parent.mkdir(exist_ok=True,parents=True)
    shutil.copyfile(work/'abi/world.rs',bindings)
    manifest=crate/'Cargo.toml'
    manifest.write_text(manifest.read_text().replace('[package]',f'[package]\nbuild = "{tag}.rs"',1))
    (crate/(tag+'.rs')).write_text('''fn main() {
    let here = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    println!("cargo:rustc-link-search=native={here}");
    println!("cargo:rustc-link-lib=static=ARCHIVE");
    println!("cargo:rerun-if-changed=libARCHIVE.a");
}'''.replace('ARCHIVE',tag))
