use std::{fs,path::Path};
type Result<T>=std::result::Result<T,String>;
mod reference { use super::*; include!("claim_reference.rs"); }
mod linked {
    use super::*;
    include!("claim_linked.rs");
    pub fn acquire(p:&Path,publish:bool)->Result<OutputLoan>{
        let mut r=OutputLoan::acquire(p)?;
        if publish {r.publish()?;}
        Ok(r)
    }
    pub fn diagnostic(p:&Path,msg:&str)->String {
        k_text(|d|k::at_prebuilt_output_error(p.to_string_lossy().as_bytes(),msg.as_bytes(),d))
    }
}
fn main(){
    let root=Path::new("claim-test");
    fs::create_dir_all(root).unwrap();
    fs::write(root.join("file"),b"occupied").unwrap();
    let p=root.join("file/not-a-directory");
    assert_eq!(reference::Output::claim(&p).err().unwrap(),linked::acquire(&p,false).err().unwrap());
    let mut claims=1;
    let a=root.join("a");
    let b=root.join("b");
    for published in [false,true] {
        let owner=linked::acquire(&a,published).unwrap();
        let busy=reference::Output::claim(&a).err().unwrap();
        assert_eq!(linked::acquire(&a,false).err().unwrap(),busy);
        let other=reference::Output::claim(&b).unwrap();
        assert!(linked::acquire(&b,true).is_err());
        drop(other);
        let replacement=linked::acquire(&b,true).unwrap();
        assert_eq!(reference::Output::claim(&a).err().unwrap(),busy);
        drop(replacement);
        drop(reference::Output::claim(&b).unwrap());
        drop(owner);
        drop(reference::Output::claim(&a).unwrap());
        claims+=1;
    }
    let mut count=0;
    let mut v=17u64;
    for i in 0..std::env::args().nth(1).unwrap().parse::<usize>().unwrap(){
        use std::os::unix::ffi::OsStrExt;
        v^=v<<13; v^=v>>7; v^=v<<17;
        let bytes=v.to_le_bytes();
        let path=Path::new(std::ffi::OsStr::from_bytes(&bytes[..i%9]));
        let e=format!("busy {v}\u{2602}\n{}",i as u8 as char);
        let want=reference::diagnostic(path,&e);
        assert_eq!(linked::diagnostic(path,&e),want,"seed 17 case {i} {bytes:?}");
        count+=1;
    }
    println!("{claims} {count}");
}
