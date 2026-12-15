import re,shutil
from pathlib import Path

def replace(path, name, body):
    src=path.read_text()
    m=re.search(r'\bfn '+name+r'\b[^{]*\{',src)
    assert m,name
    depth=1
    end=m.end()
    while depth:
        depth+=(src[end]=='{')-(src[end]=='}')
        end+=1
    path.write_text(src[:m.end()]+'\n'+body+'\n'+src[end-1:])

def setup(root):
    boundary=root/'store/col-boundary'
    boundary.mkdir(exist_ok=True)
    (boundary/'Cargo.toml').write_text("""[package]
name="col-boundary"
version="0.1.0"
edition="2021"
[lib]
path="lib.rs"
""")
    shutil.copyfile(root.parent/'native/col.rs',boundary/'lib.rs')
    shutil.copyfile(root.parent/'native/spans.rs',boundary/'spans.rs')
    with open(boundary/'lib.rs','a') as f: print('pub mod spans;',file=f)
    (boundary/'build.rs').write_text("""fn main() {
 let d = std::env::var("S").unwrap();
 println!("cargo:rustc-link-search=native={d}/native");
 println!("cargo:rerun-if-changed={d}/native/libcol.a");
 println!("cargo:rustc-link-lib=static=col");
 println!("cargo:rerun-if-changed={d}/native/libspans.a");
 println!("cargo:rustc-link-lib=static=spans");
}
""")
    manifest=root/'store/collection/Cargo.toml'
    manifest.write_text(manifest.read_text().replace('[dependencies]','[dependencies]\ncol-boundary={path="../col-boundary"}'))
    lock=root/'Cargo.lock'
    lock.write_text(lock.read_text().replace('name = "exact-collection"\nversion = "0.1.0"\ndependencies = [','name = "exact-collection"\nversion = "0.1.0"\ndependencies = [\n "col-boundary",')+'\n[[package]]\nname = "col-boundary"\nversion = "0.1.0"\n')
    p=manifest.parent/'src'
    shutil.copyfile('oracle/adapter/spans.rs',p/'coverage/spans.rs')
    shutil.copyfile('oracle/adapter/checkpoint.rs',p/'served_page/checkpoint.rs')
    replace(p/'storage.rs','collection_prefix','let mut dst=[0;6]; assert_eq!(col_boundary::col_collection_prefix(collection,&mut dst).unwrap(),6); dst')
    for file,name,args,size in [
        ('layout','layout_key','collection','7'),
        ('storage','head_key','source','10'),
        ('storage','state_key','source','11'),
        ('storage','family_key','collection, family, ordered','11'),
        ('storage','order_prefix','collection, prefix, generation','19+prefix.len()'),
        ('storage','source_record_key','source, name, false','13+name.len()')]:
        fn='record_key' if name=='source_record_key' else name
        replace(p/(file+'.rs'),name,f'let mut dst=vec![0;{size}]; let n=col_boundary::col_{fn}({args},&mut dst).unwrap(); assert_ne!(n,0); dst.truncate(n as usize); dst')
    replace(p/'storage.rs','named_record_key','let mut dst=[0;1024];let n=col_boundary::col_record_key(source,name,true,&mut dst).unwrap(); if n==0{return Err(Refusal::WrongKey)} Ok(dst[..n as usize].to_vec())')
    for f in (manifest.parent/'tests').rglob('*.rs'):
        assert f.read_bytes()==(root.parent.parent/'rust'/f.relative_to(root)).read_bytes()
