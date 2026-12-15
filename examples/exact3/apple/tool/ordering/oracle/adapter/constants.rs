#[path="abi/ordering.rs"] mod k;
fn main(){
    let mut buf=[0;128];
    let n=k::at_ordering_constants(&mut buf).unwrap();
    println!("pub const MAX_ORDER_FILE_BYTES:usize={};",n>>32);
    println!("pub const ORDER_FILE_ENV:&str={:?};",std::str::from_utf8(&buf[..n as u32 as usize]).unwrap());
}
