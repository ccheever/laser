use std::{hint::black_box,time::Instant};
fn main(){
    let input=include_str!("slate.txt");
    let rust=|s:&str|rewrite_legacy(s);
    let laser=|s:&str|adapted::rewrite_legacy(s);
    assert_eq!(rust(input),laser(input));
    println!("legacy rewrite, {} bytes, 200 calls per sample, nanoseconds",input.len());
    for i in 0..9{
        let mut times=[0;2];
        let funcs:[fn(&str)->String;2]=[rust,laser];
        for j in [i%2,1-i%2]{
            let clock=Instant::now();
            for _ in 0..200 {black_box(funcs[j](black_box(input)));}
            times[j]=clock.elapsed().as_nanos();
        }
        println!("{i} rust={} k={}",times[0],times[1]);
    }
}
