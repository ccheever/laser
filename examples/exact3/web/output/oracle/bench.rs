use std::collections::BTreeMap;
use std::hint::black_box;
use std::time::Instant;
include!("attach.rs");
#[path="output.rs"] mod k;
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
            else {
                files.insert("delivery.json".into(),b"{}".to_vec());
                files.insert("delivery.js".into(),DELIVERY_JS.as_bytes().to_vec());
                for (key,data) in &mut files {
                    let mut dst=vec![0;data.len()+128];
                    let n=k::web_delivery_attach_prepared(key.as_bytes(),data,&mut dst).unwrap();
                    dst.truncate(usize::try_from(n).unwrap());
                    *data=dst;
                }
            }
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
