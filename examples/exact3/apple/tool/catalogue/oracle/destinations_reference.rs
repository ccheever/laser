//! Execute the publication path expressions on raw Unix bytes.
use std::{path::Path,os::unix::ffi::OsStrExt};
fn emit(p:&Path) {
    println!("{}",p.as_os_str().as_bytes().iter().map(|b|format!("{b:02x}")).collect::<String>());
}
include!("destinations_original.rs");
fn main() {
    let args:Vec<_>=std::env::args_os().collect();
    let role=args[1].to_str().unwrap().parse::<u32>().unwrap();
    let base=Path::new(&args[2]);
    let path=Path::new(&args[3]);
    match role {
        1=>match base.parent(){Some(p)=>emit(p),None=>println!("-1")},
        2=>emit(&base.join("publish.lock")),
        3=>emit(&base.with_extension("building")),
        4=>emit(&base.join(path)),
        5=>emit(&base.join(SKELIOS)),
        6=>match path.strip_prefix(base){Ok(p)=>emit(p),Err(_)=>println!("-2")},
        7=>emit(&base.with_extension(format!("private-{}-{}",args[3].to_str().unwrap(),args[4].to_str().unwrap()))),
        8=>emit(&base.join("stamp")),
        9=>emit(Path::new(PRIVATE_STAMP)),
        10=>emit(path),
        11=>println!("{}",u8::from(base.as_os_str()!=path.as_os_str())),
        _=>unreachable!(),
    }
}
