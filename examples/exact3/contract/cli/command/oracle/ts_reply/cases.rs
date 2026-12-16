#[path="abi/ts_reply.rs"]
mod k;
use serde_json::{json,Value};

fn compare(raw:&[u8],fixed:bool) {
    let expected=serde_json::from_slice::<Result<Vec<String>,Value>>(raw).ok().and_then(Result::ok);
    let mut dst=vec![0;raw.len()];
    let mut ends=[0u32;3];
    let n=k::cli_command_ts_reply(raw,&mut dst,&mut ends).unwrap();
    if let Some(values)=&expected {
        assert_eq!(n,values.len() as i64,"{raw:?}");
        let mut at=0;
        for (i,s) in values.iter().enumerate() {
            at+=s.len();
            if i<3 {assert_eq!(ends[i] as usize,at,"{raw:?}");}
        }
        assert_eq!(&dst[..at],values.concat().as_bytes(),"{raw:?}");
    } else {
        assert_eq!(n,-2,"{raw:?}");
    }
    if fixed {println!("{}",json!([raw,expected]));}
}

fn main() {
    let Some(limit)=std::env::args().nth(1) else {
        let good=br#" { "Ok" : [ "a", "", "x\u0000y", "z" ] } "#;
        for i in 0..=good.len() {compare(&good[..i],true);}
        for raw in [br#"{"Ok":[]}"#.as_slice(),br#"{"\u004f\u006b":["\uD800\uDC00"]}"#,
            br#"{"Ok":["a","\n","c"]}"#,br#"{"Ok":["abc","def"]}"#,br#"{"Err":null}"#,
            br#"["Ok":[]}"#,br#"{"Ok":[]]"#,br#"{"OK":[]}"#,br#"{"Ok":null}"#,br#"{"Ok":[1]}"#,br#"{"Ok":["x",]}"#,
            br#"{"Ok":["x"]}!"#,br#"{"Ok":["x"]}  "#,b"\t{\r\"Ok\"\n:[\"\xff\"]}",
            br#"{"Ok":["\uD800"]}"#,br#"{"Ok":["\\","\"","a"]}"#,br#"{"Ok":["a"]}"#] {
            compare(raw,true);
        }
        return;
    };
    let mut seed=895919u64;
    let mut pick=|n:usize|{seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1); (seed>>32) as usize%n};
    let words=["","","\r\n","🦀","\0","x\ny","ø","\\","{","\"","\u{1f}","494243300200"];
    let limit=limit.parse::<usize>().unwrap();
    let mut accepted=0usize;
    for i in 0..limit {
        let mut values:Vec<String>=(0..pick(7)).map(|_|words[pick(words.len())].to_string()).collect();
        if i==0 {values.push("x".repeat(65536));}
        let data=if i%7==2 {json!({"Err":{"location":{"line":i}}})} else {json!({"Ok":values})};
        let mut raw=if i%5==1 {serde_json::to_vec_pretty(&data).unwrap()} else {serde_json::to_vec(&data).unwrap()};
        let pos=pick(raw.len());
        match i%6 {
            1=>raw[pos]=((i/6)%256) as u8,
            2=>raw.truncate(pos),
            3=>raw.insert(pos,pick(256) as u8),
            4=>{raw.remove(pos);},
            _=>(),
        }
        if matches!(serde_json::from_slice::<Result<Vec<String>,Value>>(&raw),Ok(Ok(_))) {accepted+=1;}
        compare(&raw,false);
    }
    println!("{limit} {accepted}");
}
