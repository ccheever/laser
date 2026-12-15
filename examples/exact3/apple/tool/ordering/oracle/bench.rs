#![allow(dead_code,unused_imports)]
use std::{hint::black_box, time::Instant};
#[derive(Debug)]
pub enum Failure { Internal(String) }
impl From<String> for Failure {
    fn from(s:String)->Self { Self::Internal(s) }
}
type Result<T> = std::result::Result<T,Failure>;
mod order_file;
#[path="abi/ordering.rs"] mod k;
fn main(){
    let data = b"# launch order\n_main\narm64:_exact_session_create\n";
    let kind=std::env::args().nth(1).unwrap();
    let now=Instant::now();
    for _ in 0..50000 {
        let bytes=black_box(data).to_vec();
        if kind=="k" {
            let mut spans=vec![0;bytes.len()+1];
            let n=k::at_validated_order_file_parse_bytes(&bytes,&mut spans).unwrap();
            assert_eq!(n,2);
            let symbols:Vec<_>=spans[..2*n as usize].chunks_exact(2).map(|p|String::from_utf8(bytes[p[0] as usize..][..p[1] as usize].to_vec()).unwrap()).collect();
            black_box((bytes,symbols));
        } else {
            let parsed=order_file::ValidatedOrderFile::parse_bytes(bytes,"sample").unwrap();
            assert_eq!(parsed.symbols().len(),2);
            black_box(parsed);
        }
    }
    println!("{}", now.elapsed().as_nanos());
}
