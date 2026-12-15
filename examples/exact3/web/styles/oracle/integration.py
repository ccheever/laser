"""Install forwarding functions in a disposable copy. Test sources stay untouched."""
from pathlib import Path as P
import shutil, os, re, subprocess, sys
from collections import Counter

def replace(s, name, replacement=''):
    m=re.search(r'(?m)^(?:pub(?:\(crate\))? )?(?:const )?fn '+name+r'\b',s)
    assert m, name
    return s[:m.start()]+replacement+s[s.index('\n}',m.end())+2:]

def prepare(work,run):
    root=P(os.environ['RUST_TREE'])
    tree=work/'reference'
    web=tree/'web'
    if not tree.exists():
        shutil.copytree(root,tree,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
    for name in ['lib.rs','styles.rs','option_color.rs','keyframes.rs']:
        shutil.copy2(root/'web/src'/name,web/'src'/name)
    ffi=work/'libwebstyles_k.rlib'
    run('rustc','--edition=2021','-O','--crate-name','webstyles_k','--crate-type=rlib',
        work/'webstyles.rs','-L',work,'-lstatic=webstyles','-o',ffi)
    original=(root/'web/build.rs').read_text()
    (web/'build.rs').write_text(original.replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}", env!("STYLE_LIB"));
    println!("cargo:rerun-if-changed={}/libwebstyles_k.rlib", env!("STYLE_LIB"));'''))
    with (web/'src/lib.rs').open('a') as f:
        f.write('\nextern crate webstyles_k;\n')
    shutil.copyfile('oracle/adapter/option_color.rs',web/'src/option_color.rs')
    shutil.copyfile('oracle/adapter/keyframes.rs',web/'src/keyframes.rs')
    path=web/'src/styles.rs'
    s=path.read_text()
    for name in ['html_css','quoted_css']:
        s=replace(s,name)
    s+='\n'+P('oracle/adapter/escape.rs').read_text()
    path.write_text(s)
    return tree
