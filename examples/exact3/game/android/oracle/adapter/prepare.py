"""Install shims only in the scratch workspace. Leave test modules byte-identical."""
import ast
import os
import shutil
from pathlib import Path

here = Path(__file__).resolve().parent
root = here.parents[1]
tree = Path(os.environ['RUST_TREE']).resolve()
stage = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'ga-overlay'
src = stage/'game/android/src'

def body(text, name, replacement, after=''):
    start=text.index('{',text.index('fn '+name,text.index(after)))
    depth=1
    end=start
    while depth:
        end+=1
        depth+=(text[end]=='{')-(text[end]=='}')
    return text[:start+1]+'\n'+replacement+'\n'+text[end:]

def swap(text, old, new):
    assert text.count(old)==1,old
    return text.replace(old,new)

def prepare(work):
    stage.mkdir(exist_ok=True)
    for path in tree.iterdir():
        if path.name not in ['game','.git','target'] and not (stage/path.name).exists():
            (stage/path.name).symlink_to(path)
    (stage/'game').mkdir(exist_ok=True)
    for path in (tree/'game').iterdir():
        dest=stage/'game'/path.name
        if path.name not in ['android','target'] and not dest.exists():
            if path.is_file(): shutil.copy2(path,dest)
            else: dest.symlink_to(path)
    shutil.copytree(tree/'game/android',src.parent,dirs_exist_ok=True)
    for path in here.glob('*.rs'):
        shutil.copyfile(path,src/path.name)
    lib=(src/'lib.rs').read_text()
    lib=swap(lib,'#![forbid(unsafe_code)]','''#![deny(unsafe_code)]
#[allow(unsafe_code,dead_code,unused_imports)]
mod k {
    include!("bindings.rs");
}''')
    (src/'lib.rs').write_text(lib)
    shutil.copyfile(work/'abi/api.rs',src/'bindings.rs')
    (src.parent/'build.rs').write_text('''fn main() {
    println!("cargo:rerun-if-env-changed=GA_ARCHIVE");
    println!("cargo:rustc-link-search=native={}",std::env::var("GA_ARCHIVE").unwrap());
    println!("cargo:rustc-link-lib=static=ga");
}''')
    os.environ['GA_ARCHIVE']=str(work)
    # Materialize the Rust constant from the committed K bytes.
    rows=[ast.literal_eval(line.split('=',1)[1]) for line in (root/'keys.lsrk').read_text().splitlines() if line.startswith('const ga_')]
    codes,names=rows
    table=''.join(f'    ({code}, "{names[i*12:i*12+12].decode().strip()}"),\n' for i,code in enumerate(codes))
    (src/'keys.rs').write_text('pub const KEY_TABLE:&[(i32,&str)]=&[\n'+table+'''];
pub fn android_keycode_to_physical(keycode:i32)->Option<&'static str>{
    let id=crate::k::ga_key(keycode).unwrap();
    id.checked_sub(1).map(|i|KEY_TABLE[i as usize].1)
}
''')
    save=src/'save.rs'
    original=(tree/'game/android/src/save.rs').read_text()
    save.write_text(save.read_text()+original[original.index('#[cfg(any(target_os'):])
    adapt()
    for path in (tree/'game/android').rglob('*.rs'):
        if 'tests' in path.parts or path.name.endswith('_tests.rs'):
            assert (src.parent/path.relative_to(tree/'game/android')).read_bytes()==path.read_bytes()
    return stage/'game'

def adapt():
    surface()

def surface():
    path=src/'vulkan.rs'
    code=body(path.read_text(),'select_capabilities','Capabilities(crate::k::ga_caps(supported.0).unwrap())')
    code=body(code,'detach_surface<D:', '''
    let mut q=0;
    let mut failed=false;
    let mut error=None;
    loop {
        q=crate::k::ga_detach(*attached,q,failed).unwrap();
        failed=match q {
            0|1=>{*attached=false; return Ok([Closure::Released,Closure::DeviceLost][q as usize]);}
            2=>return Err(Refusal(error.unwrap())),
            3|5=>d.is_lost(),
            4=>{error=d.detach_surface(SURFACE).err();error.is_some()}
            _=>unreachable!()
        };
    }''')
    code=swap(code,'self.attached = true;', 'self.attached=crate::k::ga_surface(self.attached,0,true).unwrap();')
    code=body(code,'fits(', 'crate::k::ga_surface(self.attached,2,true).unwrap()')
    code=body(code,'close_lost(', 'self.attached=crate::k::ga_surface(self.attached,3,true).unwrap();')
    path.write_text(code)
