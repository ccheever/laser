from pathlib import Path
import os,shutil
s=Path(os.environ['S'])
root=s/'overlay'
gpu=Path(os.environ['RUST_TREE'])/'gpu'
if root.exists(): shutil.rmtree(root)
shutil.copytree(gpu,root,ignore=shutil.ignore_patterns('target','.git'))
src=root/'bake/src'
here=Path(__file__).resolve().parent
def patch(file,start,end,replacement):
    p=src/file
    t=p.read_text()
    a=t.index(start)
    b=t.index(end,a+len(start))
    p.write_text(t[:a]+replacement+'\n'+t[b:])
shutil.copyfile(here/'coordinate_one.rs',src/'coordinate_one.rs')
# The sole unsafe code is the generated binding module.
patch('lib.rs','#![forbid(unsafe_code)]','mod reflect;', '''#![deny(unsafe_code)]
#[allow(unsafe_code)]
mod bindings {
    include!(concat!(env!("S"), "/abi/bake.rs"));
}
use bindings::ffi;''')
(root/'bake/build.rs').write_text('''fn main() {
    println!("cargo:rustc-link-search=native={}",std::env::var("S").unwrap());
    println!("cargo:rustc-link-lib=static=bake");
    println!("cargo:rerun-if-changed={}/libbake.a",std::env::var("S").unwrap());
}''')
patch('rewrite.rs','fn write_manifest(', '#[cfg(test)]',(here/'publish.rs').read_text())
patch('rewrite.rs','    ranges.sort_by_key', '    Ok(())',(here/'compact.rs').read_text())
patch('compiler.rs','struct TempDir','/// What the bake','')
patch('compiler.rs','pub(crate) fn compile_in(', '#[cfg(all(test',(here/'compiler.rs').read_text())
patch('game.rs','struct Module', '/// Returns a complete', (here/'ledger.rs').read_text()+(here/'game.rs').read_text())
patch('game.rs','use std::collections::','/// The ledger','use std::collections::BTreeMap;')
patch('reflect.rs','        let key = exact_gpu_manifest::shader_text_key(wgsl);','        Ok(Self', '''        let mut digest=[0;32];
        assert!(crate::ffi::gb_key(wgsl.as_bytes(), &mut digest).unwrap());
        let key=ShaderKey(digest);''')
patch('reflect.rs','    use BindingKind::*;', 'pub fn reflect_wgsl', (here/'classify.rs').read_text()+(here/'binding.rs').read_text())
patch('reflect.rs','        // Exhaustive,', '        for ((entry, location)', '')
p=src/'reflect.rs'
p.write_text(p.read_text().replace('*input != Some(format)','!crate::ffi::gb_vertex_kind(attribute.format.clone() as u32, input.map_or(u32::MAX, |k|k as u32)).unwrap()'))
patch('reflect.rs','    let check = format!(', '    let module = naga::front::wgsl::parse_str(&check)', '''    let mut text = vec![0;source.len()+256];
    let n=crate::ffi::gb_effect(source.as_bytes(), &mut text).unwrap();
    text.truncate(n as usize);
    let check=String::from_utf8(text).unwrap();''')
