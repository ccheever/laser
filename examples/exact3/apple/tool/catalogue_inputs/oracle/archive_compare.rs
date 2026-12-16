#![allow(dead_code)]
#[path="adapter/bridge.rs"] mod at_ci;
mod linked {
    include!("adapter/archive.rs");
    pub(super) fn archive(prefix:bool,t:&str,d:&str,p:&str)->Vec<String>{
        if prefix {rust_archive_args(t,d,p)} else {rust_archive_in(t,d,p)}
    }
}
mod reference {
    include!(concat!(env!("W"),"/archive_support.rs"));
    include!(concat!(env!("RUST_TREE"),"/apple/tool/src/build/archive_recipes.rs"));
    pub(super) fn archive(prefix:bool,t:&str,d:&str,p:&str)->Vec<String>{
        if prefix {rust_archive_args(t,d,p)} else {rust_archive_in(t,d,p)}
    }
}
fn main(){
    let mut bad=0;
    for (t,d,p) in [("t\0u","d","p"),("t","d\0","p"),("t","d","\0")] {
        for prefix in [false,true] {
            let want=reference::archive(prefix,t,d,p);
            let got=linked::archive(prefix,t,d,p);
            if want!=got {bad+=1; eprintln!("{prefix} {t:?} {d:?} {p:?} expected {} got {}",want.len(),got.len())}
        }
    }
    assert_eq!(bad,0);
}
