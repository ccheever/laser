mod k {include!("native/port.rs");}
fn main(){
    let mut bytes=[0u8;192];
    let len=k::ns_launch(&mut bytes,&mut [0.;2],&mut [0;2]).unwrap();
    print!("{}",std::str::from_utf8(&bytes[..len as usize]).unwrap().split('\0').next().unwrap());
}
