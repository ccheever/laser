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
    if workload=="repeated" {
        use std::io::Write;
        let names=vec!["a".to_owned();100_000];
        let mut rows=b"# Symbols:\n".to_vec();
        for i in 0..100_000 {writeln!(&mut rows,"0x{i:x}\t0\t[1] a").unwrap()}
        let now=Instant::now();
        if kind=="k" {k::verify_link_map_order(black_box(&rows),black_box(&names)).unwrap()}
        else {order_file::verify_link_map_order(black_box(&rows),black_box(&names)).unwrap()}
        println!("{}",now.elapsed().as_nanos());
        return
    }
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
