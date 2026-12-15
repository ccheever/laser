"""Copy the packaged library and dependent to scratch. Preserve all tests."""
import re, shutil
from pathlib import Path

def prepare(work,crate,rust):
    d=work/"integration"
    d.mkdir(exist_ok=True)
    src=Path("oracle/adapter")
    (d/"Cargo.toml").write_text("""[workspace]
resolver="3"
members=["toml","piece-table","kffi"]
[workspace.package]
version="0.0.0"
edition="2024"
license="MIT"
[patch.crates-io]
toml={path="toml"}
""")
    ffi=d/"kffi"
    ffi.mkdir(exist_ok=True)
    (ffi/"Cargo.toml").write_text("""[package]
name="kffi"
version="0.1.0"
edition="2021"
[lib]
path="lib.rs"
""")
    (ffi/"lib.rs").write_text('include!(env!("BINDINGS"));\n')
    (ffi/"build.rs").write_text('fn main(){println!("cargo:rustc-link-search=native={}",std::env::var("LIBDIR").unwrap());println!("cargo:rustc-link-lib=static=reader");}\n')
    shutil.copytree(rust/"piece-table",d/"piece-table",dirs_exist_ok=True)
    dest=d/"toml"
    shutil.copytree(crate/"src",dest/"src",dirs_exist_ok=True)
    shutil.copy(crate/"README.md",dest)
    manifest=(crate/"Cargo.toml").read_text().split("[dev-dependencies.itertools]")[0]
    manifest=manifest.split("[[example]]")[0]+manifest[manifest.index("[dependencies.anstream]"):]
    manifest+="""
[dependencies.kffi]
path="../kffi"
[dev-dependencies]
serde={version="1",features=["derive"]}
serde_json="1"
"""
    (dest/"Cargo.toml").write_text(manifest)
    shutil.copy(src/"bridge.rs",dest/"src/bridge.rs")
    lib=dest/"src/lib.rs"
    lib.write_text(lib.read_text()+"\nmod bridge;\n")
    for path,fn,call in [("parser/detable","pub fn parse(","crate::bridge::parse(input)"),
                         ("error","fn translate_position(","crate::bridge::position(input, index)")]:
        file=dest/f"src/de/{path}.rs"
        code=file.read_text()
        start=code.index("{",code.index(fn))+1
        end=code.index("\n    }" if path!="error" else "\n}",start)
        file.write_text(code[:start]+"\n    "+call+code[end:])
    lock=src/"Cargo.lock"
    if lock.exists(): shutil.copy(lock,d)
    return d/"Cargo.toml"
