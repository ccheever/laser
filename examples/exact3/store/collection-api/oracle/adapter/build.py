from pathlib import Path
import shutil, os
root = Path(os.environ["LANE_ROOT"])
here = Path(__file__).parent
work = root/"scratch/integrated"
work.mkdir(exist_ok=True)
store=root/"rust/store"
members=["api","collection-api","collection","memory","files","web","sqlite"]
for name in members:
    dest=work/name
    src=store/name
    dest.mkdir(exist_ok=True)
    manifest=(src/"Cargo.toml").read_text()
    if name in ["sqlite","web"]:
        manifest=manifest.split("[dev-dependencies]")[0].split("[target.'cfg(not(target_arch = \"wasm32\"))'.dev-dependencies]")[0]
    if name=="collection-api":
        manifest=manifest.replace('[dependencies]', '[dependencies]\nca-boundary = {path="../boundary"}')
        shutil.copytree(src/"src",dest/"src",dirs_exist_ok=True)
    elif not (dest/"src").exists(): (dest/"src").symlink_to(src/"src")
    if name in ["collection-api","collection"] and not (dest/"tests").exists():
        (dest/"tests").symlink_to(src/"tests")
    (dest/"Cargo.toml").write_text(manifest)
(work/"Cargo.toml").write_text('''[workspace]
resolver="2"
members=["api","memory","files","web","sqlite","collection-api","collection","boundary"]
[workspace.package]
version="0.1.0"
license="MIT"
edition="2021"
''')
shutil.copyfile(root/"rust/Cargo.lock",work/"Cargo.lock")
boundary=work/"boundary"
boundary.mkdir(exist_ok=True)
(boundary/"Cargo.toml").write_text('''[package]
name="ca-boundary"
version="0.1.0"
edition="2021"
[lib]
path="lib.rs"
''')
shutil.copyfile(root/"scratch/native/collection.rs",boundary/"lib.rs")
(boundary/"build.rs").write_text('''fn main(){
 println!("cargo:rustc-link-search=native={}/native",std::env::var("S").unwrap());
 println!("cargo:rustc-link-lib=static=collection");
}
''')
p=work/"collection-api/src"
shutil.copyfile(here/"number.rs",p/"source/number.rs")
digest=p/"digest.rs"
digest.write_text((here/"digest.rs").read_text()+'\n#[cfg(test)]'+digest.read_text().split('#[cfg(test)]',1)[1])
schema=p/"schema.rs"
schema.write_text(schema.read_text().split("    fn validate_owners")[0].replace('use crate::ordered::{Map, Set};','').replace('Descriptor, Holding,','Descriptor,')+(here/"schema.rs").read_text())
