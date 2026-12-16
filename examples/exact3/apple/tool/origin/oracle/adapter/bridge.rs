#![allow(dead_code,unused_imports)]
include!(concat!(env!("ORIGIN_WORK"),"/traced.rs"));

pub fn bytes(mut emit: impl FnMut(&mut [u8])->Result<i64,LaserError>) -> Vec<u8> {
    let size=emit(&mut []).unwrap();
    let mut data=vec![0;u32::try_from(-size).unwrap() as usize];
    assert_eq!(emit(&mut data).unwrap(),-size);
    data
}
pub fn text(emit: impl FnMut(&mut [u8])->Result<i64,LaserError>) -> String {
    String::from_utf8(bytes(emit)).unwrap()
}
pub fn asset(index:u32)->String {text(|dst|at_origin_assets(index,dst))}
pub fn words(value:String)->Vec<String> {
    if value.is_empty(){return Vec::new()}
    value.split('\0').map(String::from).collect()
}

#[link(name="origin",kind="static")]
unsafe extern "C" {}
fn trace(name:&str){
    use std::io::Write;
    if let Some(path)=std::env::var_os("ORIGIN_TRACE"){
        let mut file=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
        file.write_all(format!("{name}\n").as_bytes()).unwrap();
    }
}
