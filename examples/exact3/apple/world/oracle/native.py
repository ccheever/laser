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

def prepare(dst,work):
    from pathlib import Path
    crate=dst/'apple/world'
    src=crate/'src'
    link(crate,work,src/'k.rs')
    lib=src/'lib.rs'
    lib.write_text(lib.read_text()+'\nmod k;\n')
    for file in sorted(Path('oracle/adapter').glob('*.rs')):
        target=src/file.name
        old=target.read_text()
        text=file.read_text()
        if '#[cfg(test)]\nmod tests {' in old:
            text+='\n#[cfg(test)]\nmod tests {'+old.split('#[cfg(test)]\nmod tests {')[1]
        target.write_text(text)
    from overlay import apply
    apply(src)
