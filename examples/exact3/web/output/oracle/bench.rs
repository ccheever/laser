use std::collections::BTreeMap;
use std::hint::black_box;
use std::time::Instant;
include!("attach.rs");
#[path="output.rs"] mod k;
include!("host_map.rs");
mod web_output_k { pub use super::k::*; pub(crate) use super::file_map; }
mod output {
    use super::k;
    include!("bench_adapter.rs");
}
include!("bench_delivery.rs");
fn main() {
    let engine=std::env::args().nth(1).unwrap();
    let paths=["index.html","posts/0/index.html"];
    let html="body".repeat(256)+"</body></html>";
    let begin=Instant::now();
    let mut count=0;
    for _ in 0..500 {
        for name in paths {
            let mut files=BTreeMap::from([(name.to_owned(),html.as_bytes().to_vec())]);
            if engine=="rust" { attach_prepared(b"{}".to_vec(), &mut files); }
            else {attach_k(b"{}".to_vec(), &mut files);}
            count+=black_box(&files)[name].len();
            if count<4096 {
                let mut expected=BTreeMap::from([(name.to_owned(),html.as_bytes().to_vec())]);
                attach_prepared(b"{}".to_vec(), &mut expected);
                assert_eq!(files,expected);
            }
        }
    }
    println!("{} {}",begin.elapsed().as_nanos(),count);
}
