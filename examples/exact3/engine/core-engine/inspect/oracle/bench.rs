include!("abi/inspect.rs");
use std::hint::black_box;
use std::time::Instant;

fn render(p: &Place,k:bool)->String {
    if !k { return format!("{p}") }
    let mut dst=vec![0;p.file.len()+22];
    let size=ce_place_fmt(p.file.as_bytes(),p.line,p.col,&mut dst).unwrap();
    dst.truncate(size.try_into().unwrap());
    String::from_utf8(dst).unwrap()
}
fn main(){
    let inputs:Vec<_>=include_str!("vectors.tsv").lines().filter_map(|row|{
        let mut v=row.split('\t');
        if v.next()?!="place" {return None}
        let p=Place{file:v.next()?.into(),line:v.next()?.parse().unwrap(),col:v.next()?.parse().unwrap()};
        assert_eq!(render(&p,true),render(&p,false));
        Some(p)
    }).collect();
    assert!(!inputs.is_empty());
    let batch=|k|{
        let mut sum=0;
        let start=Instant::now();
        for _ in 0..5000 {
            for p in &inputs { sum+=black_box(render(black_box(p),k)).len(); }
        }
        (start.elapsed().as_nanos(),sum)
    };
    println!("calls rust_ns k_ns bytes");
    for i in 0..8 {
        let (a,b)=(batch(i%2!=0),batch(i%2==0));
        assert_eq!(a.1,b.1);
        let (r,k)=if i%2==0 {(a,b)}else{(b,a)};
        println!("{} {} {} {}",inputs.len()*5000,r.0,k.0,r.1);
    }
}
