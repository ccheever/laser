#[path="abi/load.rs"]
#[allow(dead_code)]
mod k;
use std::hint::black_box;
use std::time::Instant;
fn main() {
    let text = include_str!("let.contract").as_bytes();
    let expected = contract::plan_digest(text);
    let sample = |kernel:bool|{
        let start=Instant::now();
        for _ in 0..4000 {
            let text=black_box(text);
            let hash=if kernel {
                let mut bytes=vec![0;64];
                assert_eq!(k::cli_graph_digest(text,&mut bytes).unwrap(),64);
                String::from_utf8(bytes).unwrap()
            } else {contract::plan_digest(text)};
            assert_eq!(hash,expected);
        }
        start.elapsed().as_nanos()
    };
    println!("pair,rust_ns_4000,k_ns_4000,repeat_ns_4000");
    for i in 0..21 {
        let (r,k)=if i%2==0 {(sample(false),sample(true))} else {let k=sample(true);(sample(false),k)};
        println!("{i},{r},{k},{}",sample(false));
    }
}
