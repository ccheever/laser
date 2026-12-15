import os,shutil
from pathlib import Path
base=Path(__file__).resolve().parent
root=Path('text/coretext')
src=root/'src'
original=Path(os.environ['RUST_TREE'])/root
for f in (original/'src').rglob('*.rs'):
    shutil.copyfile(f,root/f.relative_to(original))
def read(name): return (base/name).read_text()
def replace(file,start,stop,body):
    path=src/file
    text=path.read_text()
    a=text.index(start)
    b=text.index(stop,a+len(start)) if stop else len(text)
    path.write_text(text[:a]+body+'\n'+text[b:])
replace('ffi.rs','    pub fn fill(&mut self, s: &str)',None,read('utf.rs'))
replace('certify.rs','//! Fail-closed','#[cfg(test)]\nmod tests',read('certify.rs'))
(src/'certify/tables.rs').unlink()
(root/'build.rs').write_text('''fn main() {
    let dir=std::env::var("CT_ABI").unwrap();
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static=ct");
    println!("cargo:rerun-if-changed={dir}/libct.a");
}''')
