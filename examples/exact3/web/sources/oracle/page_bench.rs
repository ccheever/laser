use std::{hint::black_box, time::Instant};
include!(env!("BINDINGS"));
fn main() {
    for app in [false,true] {
        let answer=pages::page_helpers(app);
        let mut bytes=vec![0;answer.len()];
        assert_eq!(web_sources_page_helpers(app as u8,&mut bytes).unwrap(),answer.len() as i64);
        assert_eq!(answer.as_bytes(),bytes);
        eprintln!("app={app} bytes={} rust_capacity={}",bytes.len(),answer.capacity());
    }
    for round in 0..11 {
        let mut samples=[0;3];
        for j in 0..3 {
            let k=(round+j)%3;
            let start=Instant::now();
            let mut total=0;
            for i in 0..1000 {
                let app=black_box(i%2==0);
                let body=if k==1 {
                    let mut buf=vec![0;12288];
                    let n=web_sources_page_helpers(app as u8,&mut buf).unwrap();
                    assert!(n>0);
                    buf.truncate(n as usize);
                    String::from_utf8(buf).unwrap()
                } else {
                    pages::page_helpers(app)
                };
                total+=black_box(body).len();
            }
            samples[k]=start.elapsed().as_nanos();
            assert_eq!(total,500*(pages::page_helpers(true).len()+pages::page_helpers(false).len()));
        }
        println!("{} {} {}",samples[0],samples[1],samples[2]);
    }
}
