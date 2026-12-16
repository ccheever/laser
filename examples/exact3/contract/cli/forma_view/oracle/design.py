"""Join the published Forma parser and adapt only the design constructor."""
import os,re,shutil
from pathlib import Path as P

provider=P('vendor/forma')

def join(d):
    for f in provider.rglob('*'):
        if f.is_file():
            assert f.read_bytes()==(P('../../../forma')/f.relative_to(provider)).read_bytes(),f
    shutil.copyfile(provider/'types.lsrk',d/'forma_types.lsrk')
    body='\n'.join((provider/'core'/(f+'.lsrk')).read_text() for f in ('name','lex','conditions','grammar'))
    # Re-export the provider's existing lookup in the scratch ABI.
    scale=d/'scale.lsrk'
    scale.write_text(scale.read_text().replace('fn ks_len_row(', 'pub fn ks_len_row('))
    body+='\n@export_abi\npub fn cli_fv_scale_index(name: Slice[u8]) -> u32:\n\treturn ks_len_row(name)\n'
    return 'from "scale.lsrk" import ks_len_row\nfrom "forma_types.lsrk" import FormaScan\n',re.sub(r'(?m)^from .*\n','',body)

def adapter():
    template=(provider/'oracle/adapter/syntax.rs').read_text()
    # Keep the provider's typed row reader. The call and storage growth
    # below are shared by the integrated adapter and the differential test.
    return template[template.index('struct Row'):template.index('/// Parse into')]+P('oracle/adapter/parse.rs').read_text()

def oracle():
    return '''mod adapted_design {
use exact_forma::{Component,Param,Diagnostic,Design,DialKind,Dial,Axis,At,Token,When};
use crate::fv_bindings as k;
'''+adapter()+'}\n'

def reset(tree,rust):
    for rel in ['Cargo.lock','kernel/style/Cargo.toml','kernel/style/src/style/scale.rs','forma/Cargo.toml','forma/src/syntax.rs']:
        if (tree/rel).read_bytes()!=(rust/rel).read_bytes():
            shutil.copyfile(rust/rel,tree/rel)
    bindings=tree/'fv-design-bindings'
    assert not (rust/'fv-design-bindings').exists()
    if bindings.exists():shutil.rmtree(bindings)

def install(tree,work):
    # As in the provider's own integration, keep FFI out of the safe crate.
    bindings=tree/'fv-design-bindings'
    (bindings/'src').mkdir(parents=True)
    (bindings/'Cargo.toml').write_text('[package]\nname="fv-design-bindings"\nversion="0.1.0"\nedition="2021"\n')
    shutil.copyfile(work/'abi/view.rs',bindings/'src/lib.rs')
    (bindings/'build.rs').write_text('''fn main(){
        let dir=std::env::var("FV_LIB").unwrap();
        println!("cargo:rustc-link-search=native={dir}");
        println!("cargo:rustc-link-lib=static=view");
        println!("cargo:rerun-if-changed={dir}/libview.a");
    }''')
    manifest=tree/'forma/Cargo.toml'
    manifest.write_text(manifest.read_text().replace('[dependencies]', '[dependencies]\nfv-design-bindings = { path = "../fv-design-bindings" }'))
    manifest=tree/'kernel/style/Cargo.toml'
    manifest.write_text(manifest.read_text().replace('[dependencies]', '[dependencies]\nfv-design-bindings = { path = "../../fv-design-bindings" }'))
    scale=tree/'kernel/style/src/style/scale.rs'
    text=scale.read_text()
    a=text.index('pub fn row(')
    scale.write_text(text[:a]+P('oracle/adapter/scale.rs').read_text()+text[text.index('\n}',a)+2:])
    lock=tree/'Cargo.lock'
    pre,*packages=lock.read_text().split('[[package]]')
    i,=[i for i,p in enumerate(packages) if p.startswith('\nname = "exact-forma"')]
    packages[i]=packages[i].replace(' "libc",',' "fv-design-bindings",\n "libc",')
    i,=[i for i,p in enumerate(packages) if p.startswith('\nname = "exact-kernel-style"')]
    packages[i]=packages[i].replace(' "exact-svg-parse",',' "exact-svg-parse",\n "fv-design-bindings",')
    packages.append('\nname = "fv-design-bindings"\nversion = "0.1.0"\n\n')
    lock.write_text('[[package]]'.join([pre]+sorted(packages)).rstrip()+'\n')
    path=tree/'forma/src/syntax.rs'
    text=path.read_text()
    a=text.index('/// Parse a `.forma`')
    b=text.index('\n}',text.index('pub fn parse(',a))+2
    path.write_text(text[:a]+'use crate::component::{Component,Param};\nuse fv_design_bindings as k;\n'+adapter()+text[b:])
