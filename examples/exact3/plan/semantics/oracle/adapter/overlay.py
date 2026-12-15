from pathlib import Path
import os, shutil, re

here=Path(__file__).parent

def replace(s,name,body):
    m=re.search(r'(?m)^( *)pub fn '+name+r'\b[^{}]*\{',s)
    assert m,name
    end=s.index('\n'+m[1]+'}',m.end())
    return s[:m.end()]+'\n'+m[1]+'    '+body+s[end:]

def prepare(work,rust):
    tree=work/'overlay'
    shutil.copytree(rust,tree,symlinks=True)
    plan=tree/'plan'
    ffi=tree/'plan-semantics-k'
    ffi.mkdir()
    (ffi/'Cargo.toml').write_text('[package]\nname="plan-semantics-k"\nversion="0.0.1"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    shutil.copy(work/'semabi/sem.rs',ffi/'lib.rs')
    os.environ['SEM_LIB']=str(work)
    (ffi/'build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native={}",env!("SEM_LIB"));println!("cargo:rustc-link-lib=static=sem");}\n')
    path=plan/'Cargo.toml'
    path.write_text(path.read_text().replace('[dependencies]','[dependencies]\nplan-semantics-k = { path = "../plan-semantics-k" }'))
    path=tree/'Cargo.lock'
    lock=path.read_text()
    at=lock.index('dependencies = [',lock.index('name = "exact-plan"'))+len('dependencies = [')
    path.write_text(lock[:at]+'\n "plan-semantics-k",'+lock[at:]+'\n[[package]]\nname = "plan-semantics-k"\nversion = "0.0.1"\n')
    shutil.copy(work/'projection.rs',plan/'src')
    (plan/'src/components.rs').write_text('#![allow(missing_docs)]\n'+(here/'components.rs').read_text())
    path=plan/'src/lib.rs'
    s=replace(path.read_text(),'is_portable_asset_path','plan_semantics_k::ffi::plan_is_portable_asset_path(source.as_bytes()).unwrap()')
    path.write_text(s)
    return tree
