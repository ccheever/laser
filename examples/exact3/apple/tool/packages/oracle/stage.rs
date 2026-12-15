use std::path::Path;
use std::cell::RefCell;
thread_local! {static EVENTS:RefCell<(u8,Vec<u8>)>=RefCell::new((0,vec![]));}
fn field(b:&mut Vec<u8>,s:&[u8]){b.extend((s.len() as u32).to_le_bytes());b.extend(s);}
mod fs {
    use super::*;
    pub fn create_dir_all(p:&Path)->Result<(),String>{
        EVENTS.with(|cell|{
            let mut x=cell.borrow_mut();
            let failed=x.0==1;
            x.1.extend([6,0,failed as u8]);
            field(&mut x.1,p.as_os_str().as_encoded_bytes());
            field(&mut x.1,b"");
            if failed {Err("mkdir".into())}else{Ok(())}
        })
    }
    pub fn read(p:impl AsRef<Path>)->Result<Vec<u8>,String>{
        EVENTS.with(|cell|{
            let mut x=cell.borrow_mut();
            let name=p.as_ref().file_name().unwrap().as_encoded_bytes();
            let dst=p.as_ref().starts_with("HostAPI");
            let mut data=name[..4].to_vec();
            if name.starts_with(b"ExactApp") {data.clear();}
            if name.starts_with(b"ExactReg") {data=vec![0,255,0,1,2];}
            let mut failed=false;
            if dst {
                match x.0 {
                    0|5|8=>failed=true,
                    6=>data.push(3),
                    7=>data.reverse(),
                    _=>(),
                }
            } else {
                failed=match x.0 {
                    2|10=>name.starts_with(b"ExactModules"),
                    3=>name.starts_with(b"ExactApp"),
                    4=>name.starts_with(b"ExactReg"),
                    _=>false,
                };
            }
            x.1.extend([8,dst as u8,failed as u8]);
            field(&mut x.1,name);
            field(&mut x.1,&data);
            if failed {Err("read failed".into())}else{Ok(data)}
        })
    }
    pub fn write(p:impl AsRef<Path>,bytes:Vec<u8>)->Result<(),String>{
        EVENTS.with(|cell|{
            let mut x=cell.borrow_mut();
            let failed=x.0==5;
            x.1.extend([13,2,failed as u8]);
            field(&mut x.1,p.as_ref().file_name().unwrap().as_encoded_bytes());
            field(&mut x.1,&bytes);
            if failed {Err("write failed".into())}else{Ok(())}
        })
    }
}
fn host(out:&Path)->Result<(),String>{
    STAGE_BODY
    Ok(())
}
fn hex(s:&[u8])->String{s.iter().map(|b|format!("{b:02x}")).collect()}
fn main(){
    for case in 0..11u8{
        EVENTS.with(|cell|*cell.borrow_mut()=(case,vec![]));
        let error=host(Path::new("")).err().unwrap_or_default();
        EVENTS.with(|cell|println!("interfaces\t{case:02x}{}\t{}",hex(&cell.borrow().1),hex(error.as_bytes())));
    }
}
