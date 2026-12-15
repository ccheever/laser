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
    shutil.copy(here/'validation.rs',plan/'src')
    s=s.replace('mod components;', 'mod components;\nmod validation;')
    for name,arg in [('is_css_family_name','member'),('is_account_source','name'),('runner_owned_source','name'),('host_owned_source','name'),('hatch_platform_bit','platform')]:
        s=replace(s,name,f'plan_semantics_k::ffi::plan_{name}({arg}.as_bytes()).unwrap()'+(' as u16' if name=='hatch_platform_bit' else ''))
    for name,body in {
        'unscoped':'match plan_semantics_k::ffi::plan_semantics_source(0,0,false,name.as_bytes()).unwrap() {0=>Self::Ordinary,1=>Self::Runner,_=>unreachable!()}',
        'host_owned':'validation::source(self,1)',
        'account_scoped':'validation::source(self,2)',
        'account_field':'let id=plan_semantics_k::ffi::plan_account_field(name.as_bytes()).unwrap(); TypeKind::from_wire(u8::try_from(id).ok()?)',
        'list_maximum':'core::num::NonZeroU32::new(validation::query(self,1,ty.0,0))',
        'list_length_violation':'core::num::NonZeroU32::new(validation::query(self,2,ty.0,length as u64))',
        'pagination':'self.resource_pages.get(validation::query(self,3,resource.0,0) as usize)',
        'persistable':'validation::query(self,4,ty.0,0)!=0',
        'owner_region':'slot.owner.map(|a|RegionsId(validation::query(self,5,a.0,0)))',
        'validate_semantics':'validation::validate(self,None)',
        'validate_mutation_slot':'validation::validate(self,Some(mutation.0))',
    }.items():
        s=replace(s,name,body)
    path.write_text(s)
    return tree
