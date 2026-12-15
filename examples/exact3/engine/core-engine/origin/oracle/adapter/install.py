"""Install just the origin methods in a disposable copy of Exact3."""
from pathlib import Path as P
import os, re, shutil

def methods(text,files):
    for name in files:
        new=P("oracle/adapter",name+".rs").read_text()
        entries=re.findall(r"^    (?:pub(?:\(super\))? )?fn (\w+)\b",new,re.M)
        assert entries, name
        for entry in entries:
            pattern=r"^    (?:pub(?:\(super\))? )?fn "+entry+r"\b.*?^    }"
            body=re.search(pattern,new,re.M|re.S).group()
            text,n=re.subn(pattern,lambda _:body,text,flags=re.M|re.S)
            assert n==1,entry
    return "use ce_bindings as k;\n"+text if not text.startswith("//!") else text.replace("use super::*;","use super::*;\nuse ce_bindings as k;",1)

def install_source(src):
    for source,files in {"origin_hooks":["clock","hooks"],"terminal_reload":["reload"]}.items():
        path=src/(source+".rs")
        path.write_text(methods(path.read_text(),files))

def install(tree,abi):
    pkg=tree/"engine/core-engine"
    bindings=pkg/"ce-bindings"
    bindings.mkdir(exist_ok=True)
    (bindings/"Cargo.toml").write_text("""[package]
name = "ce-bindings"
version = "0.1.0"
edition = "2021"
[lib]
path = "lib.rs"
""")
    os.environ["CE_ORIGIN_ABI"]=str(abi)
    shutil.copy(abi/"origin.rs",bindings/"lib.rs")
    (bindings/"build.rs").write_text("""
fn main() {
    println!("cargo:rerun-if-changed={}/liborigin.a", env!("CE_ORIGIN_ABI"));
    println!("cargo:rustc-link-search=native={}", env!("CE_ORIGIN_ABI"));
    println!("cargo:rustc-link-lib=static=origin");
}
""")
    manifest=pkg/"Cargo.toml"
    manifest.write_text(manifest.read_text().replace("[dependencies]",'[dependencies]\nce-bindings = {path="ce-bindings"}'))
    lock=tree/"Cargo.lock"
    s=lock.read_text()
    start=s.index("dependencies = [",s.index('name = "exact-core-engine"'))+len("dependencies = [")
    lock.write_text(s[:start]+'\n "ce-bindings",'+s[start:]+'\n[[package]]\nname = "ce-bindings"\nversion = "0.1.0"\n')
    install_source(pkg/"src")
