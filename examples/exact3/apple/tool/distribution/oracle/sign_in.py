"""Use the sign-in test's own extractors on actual K products."""
from pathlib import Path
import subprocess,os

def verify(root,work):
    src=(root/"apple/tool/tests/sign_in.rs").read_text()
    body=src[src.index("fn linked_archive("):src.index("/// Builds the harness")]
    test=src[src.index("fn the_product_names_its_archive_and_carries_the_hooks()"):]
    test=test.replace("fn the_product_names_its_archive_and_carries_the_hooks()", "fn main()")
    cut=test.index("    let links = format!")
    test=test[:cut]+'''
    let mut classes=[0u32;19];
    let mut product=vec![0;hooks.len()];
    let n=ffi::at_auth_start(&mut product).unwrap();
    assert!(n>0);
    std::fs::write("auth-start.txt",&product[..n as usize]).unwrap();
    let n=ffi::at_auth_hooks(b"com.exact.notebook:/oauth",&mut product).unwrap();
    assert_eq!(n as usize,hooks.len());
    assert_eq!(product,hooks.as_bytes());
    let hooks=String::from_utf8(product.clone()).unwrap();
    let archive=linked_archive(map).unwrap();
    let path=archive.as_os_str().as_encoded_bytes();
    let n=ffi::at_auth_arguments(true,true,true,path,&mut classes,&mut product).unwrap();
    assert_eq!(classes[0],7);
    assert_eq!(&product[classes[6] as usize..n as usize],path);
    let n=ffi::at_auth_arguments(false,true,true,path,&mut classes,&mut product).unwrap();
    assert_eq!((n,classes[0]),(0,0));
'''+test[cut:]
    file=work/"sign_in.rs"
    file.write_text('''
use std::path::PathBuf;
fn root()->PathBuf {std::env::var_os("RUST_TREE").unwrap().into()}
include!("abi/distribution.rs");
'''+body+test)
    subprocess.run(["rustc","--edition=2021",file,"-L",work,"-lstatic=distribution","-o",work/"sign_in"],cwd=work,check=True)
    subprocess.run([work/"sign_in"],cwd=work,check=True)
    return dict(hooks=True,archive=True,disabled=True)
