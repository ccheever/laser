use exact_game_playtest::*;
use std::fmt::Write;

fn emit(group: &str, data: &[u8]) {
    let mut s=String::new();
    for b in data {write!(s,"{b:02x}").unwrap();}
    println!("{group} {s}");
}

fn codec(src:&[u8], decode:bool) {
    let mut row=vec![decode as u8];
    let res=if decode {
        base64_decode(std::str::from_utf8(src).unwrap())
    } else {Ok(base64_encode(src).into_bytes())};
    let (err,data)=match res {
        Ok(v)=>(0,v),
        Err(PlaytestError::InputRefused(m))=>(match &m[..] {
            "invalid base64 length"=>2,
            "invalid base64 character"=>3,
            "invalid base64 padding"=>4,
            _=>panic!("{m}")
        },Vec::new()),
        _=>panic!()
    };
    row.push(err);
    row.extend((src.len() as u32).to_le_bytes());
    row.extend(src);
    row.extend(data);
    emit("codec",&row);
}

fn main() {
    let fixture=include_str!(concat!(env!("PLAYTEST"),"/tests/stdio_and_interop.rs"));
    let corrupt=fixture.split("base64_encode(b\"").nth(1).unwrap().split('"').next().unwrap();
    codec(corrupt.as_bytes(),false);
    for s in ["","AAAA","x","/w==","AB==CD==","azD=","\r\nY Q=\t=","aa=a","=aaa","a=aa","aa!!","aaa!","!","éé","\x0bxxx"]{
        codec(s.as_bytes(),true);
    }
    let mut seed=0x5eedu32;
    for n in 0..32 {
        let v:Vec<_>=(0..n).map(|_|{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223); (seed>>24) as u8}).collect();
        codec(&v,false);
        codec(base64_encode(&v).as_bytes(),true);
    }
}
