#[allow(unused,non_snake_case)]
mod k { include!(env!("LANE_ABI")); }
fn main(){
    let bytes=std::fs::read("full.bin").unwrap();
    let n=u64::from_le_bytes(bytes[..8].try_into().unwrap());
    assert_eq!(k::gcx_digest(&bytes[8..]).unwrap(),n);
    println!("{n:016x} {}",(bytes.len()-8)/8);
}
