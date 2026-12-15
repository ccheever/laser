from pathlib import Path
import re
import shutil
import os
import subprocess


def install(rust,work,abi,parts):
    tree = work/'integrated'
    if not tree.exists():
        shutil.copytree(rust, tree, symlinks=True,
                        ignore=shutil.ignore_patterns('.git','.lake','target'))
    package = tree/'engine/core-engine'
    source = package/'src/style_snapshot'
    original = rust/'engine/core-engine/src/style_snapshot'
    for file in original.glob('*.rs'):
        shutil.copy(file,source/file.name)
    binding = package/'snapshot-abi'
    binding.mkdir(exist_ok=True)
    (binding/'Cargo.toml').write_text("""[package]
name = "snapshot-abi"
version = "0.1.0"
edition = "2021"
[lib]
path = "lib.rs"
""")
    crate = ''
    build = 'fn main() {\n    println!("cargo:rustc-link-search=native={}",env!("SNAPSHOT_ABI"));\n'
    for part in parts:
        name = 'snapshot_'+part
        shutil.copy(abi/(name+'.rs'),binding/(name+'.rs'))
        crate+=f'pub mod {part} {{ include!("{name}.rs"); }}\n'
        build+=f'    println!("cargo:rustc-link-lib=static={name}");\n'
        build+=f'    println!("cargo:rerun-if-changed={{}}/lib{name}.a",env!("SNAPSHOT_ABI"));\n'
    (binding/'lib.rs').write_text(crate)
    (binding/'build.rs').write_text(build+'}\n')
    manifest=package/'Cargo.toml'
    text=(rust/'engine/core-engine/Cargo.toml').read_text().replace(
        '[dependencies]','[dependencies]\nsnapshot-abi = { path = "snapshot-abi" }')
    manifest.write_text(text)
    text=(rust/'Cargo.lock').read_text()
    at=text.index('dependencies = [',text.index('name = "exact-core-engine"'))+len('dependencies = [')
    (tree/'Cargo.lock').write_text(text[:at]+'\n "snapshot-abi",'+text[at:]+
                                   '\n[[package]]\nname = "snapshot-abi"\nversion = "0.1.0"\n')
    index=source/'index.rs'
    body=index.read_text()
    body=body[:body.index('        let mut root_items')]+Path('oracle/adapter/index.rs').read_text()+body[body.index('        let mut steps_by_code'):]
    index.write_text(body+'\n'+Path('oracle/rows.rs').read_text())
    os.environ['SNAPSHOT_ABI']=str(abi)
    return tree
