from collections import Counter
from pathlib import Path
import os,json,re,shutil,subprocess,hashlib
here=Path(__file__).resolve().parent

def link(work,ref,src):
    ffi=src.parent/'cd_ffi'
    ffi.mkdir()
    # A cached build script can still watch a different checkout's archive.
    # Give each implementation and generated ABI a distinct Cargo identity.
    digest=hashlib.sha256((work/'libdiagnostics.a').read_bytes()+(work/'abi/diagnostics.rs').read_bytes()).hexdigest()
    version='0.1.0-k'+digest
    (ffi/'Cargo.toml').write_text(f'[package]\nname="cd-ffi"\nversion="{version}"\nedition="2024"\n[lib]\npath="diagnostics.rs"\n')
    (ffi/'build.rs').write_text('// '+digest+'\n'+'''fn main(){
        println!("cargo:rerun-if-changed=build.rs");
        println!("cargo:rerun-if-env-changed=CD_LIB");
        println!("cargo:rustc-link-search=native={}",std::env::var("CD_LIB").unwrap());
        println!("cargo:rustc-link-lib=static=diagnostics");
        println!("cargo:rerun-if-changed={}/libdiagnostics.a",std::env::var("CD_LIB").unwrap());
    }''')
    shutil.copyfile(work/'abi/diagnostics.rs',ffi/'diagnostics.rs')
    with (src.parent/'Cargo.toml').open('a') as f:f.write('\n[dependencies.cd-ffi]\npath="cd_ffi"\n')
    lock=ref/'Cargo.lock'
    s=lock.read_text()
    i=s.index('dependencies = [',s.index('name = "contract-lower"'))+len('dependencies = [')
    lock.write_text(s[:i]+'\n "cd-ffi",'+s[i:]+'\n[[package]]\nname = "cd-ffi"\nversion = "'+version+'"\n')
    os.environ["CD_LIB"]=str(work)
