#![allow(dead_code,unused_imports)]
#[derive(Debug)]
pub enum Failure { Internal(String) }
impl From<String> for Failure {
    fn from(s:String)->Self { Self::Internal(s) }
}
type Result<T> = std::result::Result<T,Failure>;
mod order_file;
mod adapter;
use std::{fs,path::Path};
fn reason(e:Failure)->String{let Failure::Internal(t)=e;t}
fn main(){
    assert_eq!(adapter::at_ordering_size(order_file::MAX_ORDER_FILE_BYTES as u64 + 1).unwrap(),-2);
    let mut buf=[0;64];
    let n=adapter::at_ordering_constants(&mut buf).unwrap();
    assert_eq!((n>>32) as usize,order_file::MAX_ORDER_FILE_BYTES);
    assert_eq!(&buf[..n as u32 as usize],order_file::ORDER_FILE_ENV.as_bytes());
    let dir=std::env::current_dir().unwrap();
    let order=dir.join("source");
    let exe=dir.join("exe");
    let map=dir.join("link.map");
    let missing=dir.join("missing");
    let data=b"a\nb\n";
    fs::write(&order,data).unwrap();
    let good=b"# Symbols:\n0x0\t0\t]a\n0x1\t0\t]b";
    fs::write(&map,good).unwrap();
    let r=order_file::ValidatedOrderFile::load(&order).unwrap();
    let v=adapter::ValidatedOrderFile::load(&order).unwrap();
    assert_eq!(v.bytes(),r.bytes());
    assert_eq!(v.symbols(),r.symbols());
    assert_eq!(adapter::ValidatedOrderFile::load(&missing).map_err(reason).unwrap_err(),
        order_file::ValidatedOrderFile::load(&missing).map_err(reason).unwrap_err());
    assert_eq!(adapter::ValidatedOrderFile::parse_bytes(vec![],"empty").map_err(reason).unwrap_err(),
        order_file::ValidatedOrderFile::parse_bytes(vec![],"empty").map_err(reason).unwrap_err());
    fs::write(&order,"changed").unwrap();
    // Both implementations start their own ticket sequence at one.
    // Hold Rust's candidate open so K must skip an existing name.
    let b=r.stage_private(&dir).unwrap();
    let a=v.stage_private(&dir).unwrap();
    assert_ne!(a.path(),b.path());
    assert_eq!(fs::read(b.path()).unwrap(),data);
    assert_eq!(fs::read(a.path()).unwrap(),data);
    assert_eq!(a.linker_args()[..3],b.linker_args()[..3]);
    assert_eq!(a.linker_args()[3],a.path().display().to_string());
    assert_eq!(a.verify_link_map(&missing).map_err(reason),b.verify_link_map(&missing).map_err(reason));
    a.verify_link_map(&map).unwrap();
    assert_eq!(adapter::windowed(good,&["b".into(),"a".into()],12).map_err(reason),
        order_file::verify_link_map_order(good,&["b".into(),"a".into()]).map_err(reason));
    fs::write(&map,b"").unwrap();
    assert_eq!(a.verify_link_map(&map).map_err(reason),b.verify_link_map(&map).map_err(reason));
    let p=a.path().to_owned();
    drop(a);
    assert!(!p.exists());
    drop(b);
    let mut left=vec![];
    let mut right=vec![];
    assert_eq!(adapter::stage_optional(Some(Path::new("")),&dir,&mut left).err().map(reason),
        order_file::stage_optional(Some(Path::new("")),&dir,&mut right).err().map(reason));
    let ka=adapter::append_link_tail(&dir,&exe,&mut left);
    let rb=order_file::append_link_tail(&dir,&exe,&mut right);
    match (ka,rb){
        (Ok(Some(a)),Ok(Some(b)))=>{
            assert_eq!(left[11],a.path().display().to_string());
            assert_eq!(right[11],b.path().display().to_string());
            assert_eq!(fs::read(a.path()).unwrap(),fs::read(b.path()).unwrap());
            left.remove(11);
            right.remove(11);
        }
        (Ok(None),Ok(None))=>(),
        (Err(a),Err(b))=>assert_eq!(reason(a),reason(b)),
        _=>panic!("stage disposition"),
    }
    assert_eq!(left,right);
    assert_eq!(fs::read_dir(&dir).unwrap().count(),2);
}
