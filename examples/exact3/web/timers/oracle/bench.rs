mod active {
    pub mod events {
        include!("replace.rs");
    }
}
mod turn_work;
mod k {
    include!("timers.rs");
}
use std::hint::black_box;
use std::time::Instant;

fn laser(input: &str) -> String {
    let mut bytes=vec![0; input.len()+32];
    let mut status=[99];
    let size=k::web_turn_work_emit(0,input.as_bytes(),&mut bytes,&mut status).unwrap();
    assert_eq!(status[0],0);
    bytes.truncate(size.try_into().unwrap());
    String::from_utf8(bytes).unwrap()
}

fn rust(input: &str) -> String {turn_work::instrument(input).unwrap()}

fn measure(f:fn(&str)->String, input:&str, want:&str) -> u128 {
    let start=Instant::now();
    for _ in 0..2000 {
        let result=f(black_box(input));
        assert_eq!(black_box(result.as_str()),want);
    }
    start.elapsed().as_nanos()
}

fn main(){
    let input=include_str!("mutation.js");
    let expected=rust(input);
    let k=laser(input);
    assert_eq!(expected,k);
    println!("{} {} {} {}",input.len(),expected.len(),expected.capacity(),k.capacity());
    for i in 0..10 {
        let (r,l);
        if i%2==0 {
            r=measure(rust,input,&expected);
            l=measure(laser,input,&expected);
        } else {
            l=measure(laser,input,&expected);
            r=measure(rust,input,&expected);
        }
        println!("{r} {l}");
    }
}
