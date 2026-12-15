use std::{hint::black_box,time::Instant};
fn main(){
    let src="(x, i, y) => x";
    let (a,b,_)=capture::parser::observations(src);
    let n=200000;
    let k=||{
        let now=Instant::now();
        let mut count=0;
        for _ in 0..n {count+=syntax_ffi::cs_ex_look(0,0,black_box(&a),&b).unwrap() as u32;}
        (count,a.len()*4+b.len(),now.elapsed().as_nanos())
    };
    let rust=|| capture::parser::arrow_loop(src,n);
    println!("arrow_lookahead calls rust_ns k_ns rust_token_array_bytes k_words_plus_text_bytes");
    for i in 0..11 {
        let (r,t)=if i%2==0{(rust(),k())}else{let t=k();(rust(),t)};
        assert_eq!((r.0,t.0),(n,n));
        println!("{n} {} {} {} {}",r.2,t.2,r.1,t.1);
    }
}
