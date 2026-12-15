#![allow(dead_code,unused_imports)]
use std::{hint::black_box, time::Instant};
#[derive(Debug)]
pub enum Failure { Internal(String) }
impl From<String> for Failure {
    fn from(s:String)->Self { Self::Internal(s) }
}
type Result<T> = std::result::Result<T,Failure>;
mod order_file;
#[path="pure.rs"] mod k;
fn main(){
    let data=b"# launch order\n_main\narm64:_exact_session_create\n";
    let map=b"# Symbols:\n0x1000\t0x10\t[  1] _main\n0x1010\t0x20\t[  1] _exact_session_create\n";
    let names=order_file::ValidatedOrderFile::parse_bytes(data.to_vec(),"sample").unwrap();
    let kind=std::env::args().nth(1).unwrap();
    let workload=std::env::args().nth(2).unwrap();
    let now=Instant::now();
    macro_rules! batch {
        ($module:ident) => {
            for _ in 0..50000 {
                if workload=="map" {
                    $module::verify_link_map_order(black_box(map),black_box(names.symbols())).unwrap();
                }else{
                    let parsed=$module::ValidatedOrderFile::parse_bytes(black_box(data).to_vec(),"sample").unwrap();
                    assert_eq!(parsed.symbols().len(),2);
                    if workload=="combined" {
                        $module::verify_link_map_order(black_box(map),parsed.symbols()).unwrap();
                    }
                    black_box(parsed);
                }
            }
        }
    }
    if kind=="k" { batch!(k) } else { batch!(order_file) }
    println!("{}",now.elapsed().as_nanos());
}
