"""Install only ABI shims in a disposable copy. Preserve all tests verbatim."""
from pathlib import Path
import shutil, runpy

def overlay(root, tree, work, run):
    adapter = root / 'oracle/adapter'
    dest = tree/'apple/src'
    projection(root,tree,work)
    shutil.copyfile(adapter/'catalogue.rs', work/'catalogue.rs')
    run(['rustc','--edition=2021','catalogue.rs','-Lnative=.','-lstatic=apple','-o','catalogue'],rung=2)
    catalogue=run([work/'catalogue'],rung=2)
    def shim(name):
        return (adapter/(name+'.rs')).read_text()+(catalogue if name=='links' else '')
    install(root,tree,work,dest,adapter,shim)

def projection(root,tree,work):
    provider = root/'vendor/plan/codec/oracle'
    shutil.copyfile(tree/'plan/tables/format.json',work/'format.json')
    runpy.run_path(str(provider/'names.py'))['write'](work)
    errors=(provider/'adapter/errors.rs').read_text()
    (work/'plan_errors.rs').write_text(errors.replace('use crate::{','use exact_plan::{table_id, '))

def install(root,tree,work,dest,adapter,shim):
    p = dest/'links.rs'
    old = p.read_text()
    p.write_text(old[:old.index('impl Registry {')].replace('#[cfg(not(exact_core_product))]\ninclude!("../link_table.rs");','')+shim('links')+'\n'+old[old.index('#[cfg(all(test,'):])
    p = dest/'accessibility.rs'
    old = p.read_text()
    assert old.count('accessible = true;')==3
    p.write_text(old.replace('(*raw.cast::<Registry>()).accessible = true;',
            'let r = &mut *raw.cast::<Registry>();\n    r.project(crate::apple_k::apple_accessibility(r.flags()).unwrap());'))
    p = dest/'identifiers.rs'
    old = p.read_text()
    abi=old[old.index('pub type Receive'):old.index('fn publish<')]+old[old.index('/// # Safety',old.index('fn publish<')):]
    abi=abi.replace('if cursor.is_null() {','''let op=crate::apple_k::apple_cursor_request(!cursor.is_null(),true,false).unwrap();
    if op==0 { return cursor }
    if op==1 {''')
    abi=abi.replace('if !cursor.is_null() {','if crate::apple_k::apple_cursor_request(!cursor.is_null(),false,true).unwrap()==3 {')
    abi=abi.replace('if let Ok(loaded) = session.engine() {','''let loan=session.engine();
    if crate::apple_k::apple_cursor_request(!cursor.is_null(),loan.is_ok(),false).unwrap()!=0 {
        let loaded=loan.unwrap();''')
    p.write_text(shim('identifiers')+'\n'+abi)
    # The images build script copies revision.rs into a second crate.
    # Resolve the same bindings from either consumer's module.
    revision=shim('revision')
    assert revision.count('use crate::apple_k as k;')==1
    (dest/'revision.rs').write_text(revision.replace('use crate::apple_k as k;',
        f'#[allow(dead_code,unused_imports)] #[path="{work}/abi/apple.rs"] mod k;'))
    with (dest/'lib.rs').open('a') as stream:
        for name, path in [('apple_k',work/'abi/apple.rs'), ('apple_names',work/'namesabi/names.rs'),
                           ('apple_admit_k',work/'admitabi/admit.rs'),('apple_errors',work/'plan_errors.rs'),('apple_wire',adapter/'admit.rs')]:
            stream.write(f'\n#[allow(dead_code, unused_imports)]\n#[path = "{path}"] mod {name};\n')
    (tree/'apple/build.rs').write_text('fn main() {\n'
        f'    println!("cargo:rustc-link-search=native={work}");\n'
        '    println!("cargo:rustc-link-lib=static=admit");\n'
        '    println!("cargo:rustc-link-lib=static=apple");\n'
        '    println!("cargo:rustc-link-lib=static=names");\n}\n')
