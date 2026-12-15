include!("literal.rs");
#[path="abi/forma_edit.rs"] mod k;
use std::hint::black_box;
fn laser(s:&str)->Vec<u8>{
    let mut dst=vec![0;s.len()*6+2];
    let n=k::cli_string_literal(s.as_bytes(),&mut dst).unwrap();
    dst.truncate(n.try_into().unwrap());
    dst
}
fn main(){
    let inputs:Vec<_>=INPUTS.iter().copied().chain(["","é🌿","\0\u{1f}\u{80}\u{9f}"]).collect();
    for &s in &inputs {assert_eq!(laser(s),string_literal(s).into_bytes())}
    let samples=|native:bool|{
        let start=std::time::Instant::now();
        for _ in 0..10000 {
            for &s in &inputs {
                if native {black_box(laser(black_box(s)));}
                else {black_box(string_literal(black_box(s)).into_bytes());}
            }
        }
        start.elapsed().as_nanos()
    };
    println!("Contract literals, {} calls per sample, Rust ns / K ns",inputs.len()*10000);
    println!("Peak backing in bytes, Rust {} K {}",inputs.iter().map(|s|string_literal(s).capacity()).max().unwrap(),inputs.iter().map(|s|laser(s).capacity()).max().unwrap());
    for i in 0..9 {
        let x=samples(i%2==1);
        let y=samples(i%2==0);
        if i%2==0 {println!("{x} {y}")} else {println!("{y} {x}")}
    }
}
