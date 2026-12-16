#![allow(dead_code)]
use std::{hint::black_box,time::Instant};
mod k{include!(env!("XCLI_BINDINGS"));}
include!("original_tail.rs");
include!("typed_tail.rs");

fn inputs()->Vec<Vec<u8>> {
    let mut all=vec![vec![],b"\n".to_vec(),b"\r\n".to_vec(),b"\r".to_vec(),b"x\r\r\n".to_vec(),
        b"\r\r\n\n\n\x00\t".to_vec(),b"bad\xff\xe0\x80x\n".to_vec(),b"line\r\n\xe2\x82".to_vec(),
        b"\xf0\x9f\x98\x82\n\xef\xbf\xbd".to_vec(),vec![0xff;1800]];
    for count in [1,2,15,16,17,18,19,20,31,64] {
        for end in ["","\r","\n","\r\n"] {
            for sep in ["\n","\r\n","\n\r\n"] {
                let words=(0..count).map(|i|format!("ε {i} 💡")).collect::<Vec<_>>();
                all.push((words.join(sep)+end).into_bytes());
            }
        }
    }
    all
}
fn main(){
    let cases=inputs();
    if let Some(task)=std::env::args().nth(1){
        if task=="generated"{
            let mut state=0x1f5ec27au64;
            let mut next=||{state^=state<<13;state^=state>>7;state^=state<<17;state};
            let mut invalid=0;
            for _ in 0..1_000_000{
                let mut raw=Vec::with_capacity(160);
                for _ in 0..next()%160{
                    let byte=match next()%7{0|1=>10,2=>13,_=>next() as u8};
                    raw.push(byte)
                }
                invalid+=std::str::from_utf8(&raw).is_err() as usize;
                assert_eq!(original(&raw),android_tail(&raw),"{raw:?}")
            }
            println!("1000000 {invalid}");return
        }
        let begin=Instant::now();
        for _ in 0..16{
            for raw in &cases{
                black_box(if task=="adapter"{android_tail(black_box(raw))}else{original(black_box(raw))});
            }
        }
        println!("{} {}",begin.elapsed().as_nanos(),cases.len()*16);return
    }
    for raw in &cases{
        let t=original(raw);
        assert_eq!(t,android_tail(raw),"{raw:?}");
        println!("{}",serde_json::json!([raw,t]));
    }
}
