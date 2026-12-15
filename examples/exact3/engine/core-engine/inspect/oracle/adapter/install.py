from pathlib import Path as P
import os
from workspace import pkg, write

def replace(src,name,body,indent='    '):
    a=src.index('{',src.index('fn '+name+'('))+1
    b=src.index('\n'+indent+'}',a)
    return src[:a]+'\n'+body+src[b:]

def patch(src):
    src=replace(src,'fmt','''
        let mut bytes=vec![0;self.file.len()+22];
        let n=inspect_k::ce_place_fmt(self.file.as_bytes(),self.line,self.col,&mut bytes).unwrap();
        f.write_str(std::str::from_utf8(&bytes[..usize::try_from(n).unwrap()]).unwrap())''')
    return src

def install(rust,tree,abi):
    dep=tree/pkg/'inspect-k'
    os.environ['INSPECT_ABI']=str(abi)
    write(dep/'Cargo.toml','[package]\nname="inspect-k"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    write(dep/'lib.rs',(abi/'inspect.rs').read_text())
    write(dep/'build.rs','''fn main(){
        println!("cargo:rustc-link-search=native={}",env!("INSPECT_ABI"));
        println!("cargo:rustc-link-lib=static=inspect");
        println!("cargo:rerun-if-changed={}/libinspect.a",env!("INSPECT_ABI"));
    }''')
    write(tree/pkg/'Cargo.toml',(rust/pkg/'Cargo.toml').read_text().replace('[dependencies]','[dependencies]\ninspect-k={path="inspect-k"}',1))
    lock=(rust/'Cargo.lock').read_text()
    at=lock.index('dependencies = [',lock.index('name = "exact-core-engine"'))+len('dependencies = [')
    write(tree/'Cargo.lock',lock[:at]+'\n "inspect-k",'+lock[at:]+'\n[[package]]\nname = "inspect-k"\nversion = "0.1.0"\n')
    path=pkg/'src/canonical.rs'
    code=(rust/path).read_text().replace('use std::collections::BTreeMap;','')
    write(tree/path,replace(code,'canonical',P('oracle/adapter/canonical.rs').read_text()))
    path=pkg/'src/development/mod.rs'
    write(tree/path,patch((rust/path).read_text()))
