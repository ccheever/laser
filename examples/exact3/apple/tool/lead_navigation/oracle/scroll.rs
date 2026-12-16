//! Input recorder. Every frame is a list of length-prefixed Rust strings.
#![allow(dead_code,unused_variables,unused_mut)]
use std::io::{self,Write};
type Result<T>=std::result::Result<T,String>;
struct Directory;
fn emit(words:&[&str]){
    let mut out=io::stdout().lock();
    for text in words {
        out.write_all(&u32::try_from(text.len()).unwrap().to_le_bytes()).unwrap();
        out.write_all(text.as_bytes()).unwrap();
    }
    out.write_all(&u32::MAX.to_le_bytes()).unwrap();
}
fn stage_fixture(app:&str,contract:&str)->Result<Directory>{
    emit(&["staged",app,contract]);
    Ok(Directory)
}
// STAGE
struct Device;
impl Device {
    fn start(&self,development:&bool,argv:&[&str])->Result<()>{
        emit(&[&["start",if *development{"dev"}else{"release"}][..],argv].concat());
        Ok(())
    }
}
fn read_navigation(device:&mut Device,product:&bool,arguments:&[&str])->Result<()>{
    // START
    Ok(())
}
mod http {
    pub struct Server;
    impl Server {
        pub fn accept(&self,path:&str)->String{path.to_owned()}
        pub fn answer(socket:&mut String,status:u32,body:&[u8]){
            super::emit(&["reply",socket,&status.to_string(),std::str::from_utf8(body).unwrap()]);
        }
        pub fn aborted(socket:&mut String){super::emit(&["abort",socket])}
    }
}
fn product(development:bool)->Result<((),bool)>{Ok(((),development))}
fn main()->Result<()>{
    let mut device=Device;
    let server=http::Server;
    for (name,template) in [
        ("first",include_str!("empty_first_scroll.contract")),
        ("late",include_str!("late_scroll.contract")),
        ("single","http://127.0.0.1:1"),
    ]{
        for origin in ["http://127.0.0.1:32123","http://127.0.0.1:49300"] {
            emit(&["source",template,origin]);
            stage_http_fixture(name,template,origin)?;
        }
    }
    emit(&["insets"]);
    // INSETS
    emit(&["empty"]);
    // EMPTY
    emit(&["retained"]);
    // RETAINED
    emit(&["late"]);
    // LATE
    Ok(())
}
