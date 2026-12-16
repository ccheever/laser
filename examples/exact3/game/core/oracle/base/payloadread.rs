use exact_game_core::{data, Cue, CueKey, Data, Message, Tick};
use data::DecodeError;

include!("payloadread_game.rs");

fn send(bytes: &[u8]) {
    eprintln!("{}",bytes.len());
    for block in bytes.chunks(8) {
        let mut word=[0u8;8];
        word[..block.len()].copy_from_slice(block);
        eprintln!("{}",u64::from_le_bytes(word));
    }
}

fn error(e: DecodeError) -> [u64;3] {
    match e {
        DecodeError::End{at}=>[1,at as u64,0],
        DecodeError::Invalid{at,what}=>{
            let why=match what {
                "a bool"=>1, "a length within the bytes"=>2, "a count within the bytes"=>3,
                "UTF-8"=>4, "the end of the value"=>5, _=>panic!("{what}"),
            };
            [2,at as u64,why]
        }
        other=>panic!("{other:?}"),
    }
}

fn record(result: Result<Custom,DecodeError>) {
    let mut dst=[0u64;9];
    match result {
        Err(e)=>dst[..3].copy_from_slice(&error(e)),
        Ok(Custom(tag, val, bytes, name))=>{
            dst[3]=tag.into();
            dst[4]=val as u32 as u64;
            dst[5]=bytes.len() as u64;
            dst[6]=data::fnv1a(&bytes);
            dst[7]=name.len() as u64;
            dst[8]=data::fnv1a(name.as_bytes());
        }
    }
    for word in dst { println!("{word}"); }
}

fn exercise(payload: &[u8]) {
    send(payload);
    let msg=Message{tick:Tick(5),topic:"topic".into(),payload:payload.into()};
    let cue=Cue{key:CueKey{tick:Tick(6),kind:7,source:None,n:1},payload:payload.into()};
    let a=msg.value::<Custom>();
    let b=cue.value::<Custom>();
    assert_eq!(a,b);
    record(a);
    record(b);
}

fn sample(tag: &[u8], child: &[u8], body: &[u8], name: &[u8]) -> Vec<u8> {
    let mut w=data::Writer::new();
    for field in [tag,child,body,name] { w.bytes(field); }
    w.into_bytes()
}

fn main() {
    let payload=sample(&[42,66], &[2,255,255,255,255], &[8,9], "étagère".as_bytes());
    for i in 0..=payload.len() { exercise(&payload[..i]); }
    for i in 0..payload.len() {
        let mut v=payload.clone();
        v[i]^=255;
        exercise(&v);
    }
    let mut extra=payload;
    extra.push(7);
    exercise(&extra);
    for c in [&[][..],&[3],&[0,0,0,0,128],&[1,1,2,3,4],&[7,1,2,3,4,0]] {
        exercise(&sample(&[],c,&[],&[]));
    }
    exercise(&sample(&[255],&[3,0,0,0,0],&[255,0,128],&[255]));
}
