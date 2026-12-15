// Seeded grammar comparison against the unmodified crate, before adapter installation.
mod k { include!(concat!(env!("K_ABI"), "/studio.rs")); }
use k::ffi;
use exact_studio_api::*;
use serde::{de::DeserializeOwned, Serialize};
use std::time::Instant;

struct Rng(u64);
impl Rng {
    fn next(&mut self, bound: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((self.0 >> 32) as usize) % bound
    }
}
// The adapter's event replay, copied so the comparison runs on the
// unmodified crate: K's events through serde_json's pretty formatter.
fn word(b: &[u8], at: usize) -> usize {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap()) as usize
}
fn extent(b: &[u8]) -> usize {
    match b[0] { 1 | 2 => 9 + word(b, 5), 3 => 5 + word(b, 1), 4 => 9, _ => 1 }
}
struct Event<'a>(&'a [u8]);
impl Serialize for Event<'_> {
    fn serialize<S: serde::Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        use serde::ser::{SerializeMap, SerializeSeq};
        let b = self.0;
        match b[0] {
            1 | 2 => {
                let mut rest = &b[9..9 + word(b, 5)];
                let mut next = || { let (h, t) = rest.split_at(extent(rest)); rest = t; Event(h) };
                if b[0] == 1 {
                    let mut map = out.serialize_map(Some(word(b, 1)))?;
                    for _ in 0..word(b, 1) { let k = next(); map.serialize_entry(&k, &next())?; }
                    map.end()
                } else {
                    let mut seq = out.serialize_seq(Some(word(b, 1)))?;
                    for _ in 0..word(b, 1) { seq.serialize_element(&next())?; }
                    seq.end()
                }
            }
            3 => out.serialize_str(std::str::from_utf8(&b[5..5 + word(b, 1)]).unwrap()),
            4 => out.serialize_u64(u64::from_le_bytes(b[1..9].try_into().unwrap())),
            5 => out.serialize_bool(true),
            6 => out.serialize_bool(false),
            _ => out.serialize_unit(),
        }
    }
}
fn pretty(json: &[u8]) -> String {
    let mut ev = vec![0; json.len() * 2 + 64];
    let n = ffi::st_events(json, &mut ev).unwrap();
    assert!(n > 0, "events {json:?}");
    serde_json::to_string_pretty(&Event(&ev[..n as usize])).unwrap()
}
fn check<T: DeserializeOwned + Serialize>(id: u32, src: &[u8], dst: &mut [u8], round: usize) -> bool {
    let value = serde_json::from_slice::<T>(src);
    let expected = value.as_ref().map(|x|serde_json::to_vec(x).unwrap());
    let n = ffi::st_transform(id,0,src,dst).unwrap();
    match expected {
        Ok(ref v) if n == v.len() as i64 && dst[..v.len()] == **v => {
            let want = serde_json::to_string_pretty(value.as_ref().unwrap()).unwrap();
            assert_eq!(pretty(&dst[..v.len()]), want, "pretty {id} {round} {src:?}");
            if round % 4 == 0 {
                let mut slots = vec![0; dst.len()];
                let m=ffi::st_transform(id,2,src,&mut slots).unwrap();
                assert!(m>0,"unpack {id} {round} {src:?}");
                let size=ffi::st_transform(id,1,&slots[..m as usize],dst).unwrap();
                assert!(size==n && dst[..v.len()]==**v, "pack {id} {round} {src:?}");
            }
            true
        }
        Err(_) if n == -2 => false,
        _ => panic!("type={id} round={round} input={src:?} Rust={expected:?} K={n} bytes={:?}",&dst[..n.max(0) as usize]),
    }
}
fn exercise<T: DeserializeOwned + Serialize>(id: u32, base: &[&str], rng:&mut Rng, total:usize) {
    let mut src=Vec::new();
    let mut dst=vec![0u8; 8192];
    let mut accepted=0;
    let mut projected=0;
    let junk:&[&[u8]]=&[b"1e309",b"1e-999",br#""\uD800""#,br#""\uDE00""#,b"\"\xff\"",b"false",b"null",b"[]",b"{}",b"0",b"-0",b"-1",b"65535",b"65536",b"18446744073709551615",b"18446744073709551616",b"0.",b"1e",b"1e+9",b"1.0",b"01",b"true",br#"{"\ude00":1}"#,br#""\ud801\udd02""#,br#""\u12zx""#,br#""a\\\"b""#,b"\"a\nb\"",b"[false,]",b"\"\"",b"\"\\x00\""];
    for i in 0..total {
        let body=base[rng.next(base.len())].as_bytes();
        let token=junk[rng.next(junk.len())];
        let pos=rng.next(body.len());
        src.clear();
        src.extend_from_slice(body);
        match rng.next(24) {
            0=>src.truncate(pos),
            1=>src[pos]=rng.next(256) as u8,
            2=>{src.insert(pos,rng.next(256) as u8);}
            3=>{src.remove(pos);}
            4=>src.extend_from_slice(b" x"),
            5=>{src.clear();src.extend_from_slice(token);}
            6=>{src.splice(pos..pos+1,token.iter().copied());}
            7=>{src.splice(pos..pos,b" \n\t\r".iter().copied());}
            8=>{src.clear();for &b in body { if b.is_ascii_lowercase() && rng.next(5)==0 {src.extend(format!("\\u{b:04x}").bytes());} else {src.push(b);} }}
            9=>{src.clear();src.extend(format!("{}"," ".repeat(rng.next(32))).bytes());src.extend(body);src.extend(b"\r\n");}
            10..=20=>{
                let starts:Vec<_>=body.iter().enumerate().filter(|(_,b)|**b==b'{').map(|(i,_)|i+1).collect();
                if !starts.is_empty(){
                    let at=starts[rng.next(starts.len())];
                    src.truncate(at);
                    let key=match rng.next(10){
                        0=>&body[at..at+body[at..].iter().position(|b|*b==b':').unwrap()],
                        1=>br#""\uD800""#,2=>b"\"\xff\"",3=>br#""live""#,4=>br#""message""#,
                        _=>br#""zz""#,
                    };
                    src.extend(key); src.extend(b" :\n");
                    let depth=match rng.next(100){0=>100+rng.next(900),1..=5=>rng.next(12),_=>0};
                    src.resize(src.len()+depth,b'[');src.extend(token);src.resize(src.len()+depth,b']');
                    src.extend(b", ");src.extend(&body[at..]);
                }
            }
            _=>{}
        }
        if check::<T>(id,&src,&mut dst,i) {accepted+=1;if i%4==0{projected+=1;}}
    }
    println!("type {id} {total} {accepted} {projected}");
}
fn main(){
    let mut rng=Rng(20261215);
    let n=1_050_000;
    exercise::<Scenario>(10,&[r#"{"name":"x","host":"h","url":"u","prefix":["back"],"reads":[],"fixture":[]}"#],&mut rng,n);
    exercise::<Answer>(11,&[r#"{"reply":{"failed":"x"},"url":"","method":"GET"}"#],&mut rng,n);
    exercise::<Preview>(12,&[r#"{"url":"λ","seen":[]}"#],&mut rng,n);
    exercise::<Made>(13,&[r#"{"design":"a","preview":{"url":"","seen":[]}}"#],&mut rng,n);
    exercise::<Bounds>(14,&[r#"{"live":4,"refreshes":2}"#,r#"{"refreshes":0,"live":18446744073709551615}"#,"[4,2]"],&mut rng,n);
    exercise::<Board>(15,&[r#"{"bounds":{"live":1,"refreshes":2},"cards":[],"design":"a"}"#],&mut rng,n);
    exercise::<Card>(16,&[r#"{"name":"a","host":"x","live":true,"refreshing":false,"current":false}"#],&mut rng,n);
    exercise::<Refused>(17,&[r#"{"code":"edit","message":"a","fix":"b"}"#],&mut rng,n);
    exercise::<Input>(30,&[r#""back""#,r#"{"type":{"text":"y","test_id":"x"}}"#,r#"{"press":"λ"}"#],&mut rng,n);
    exercise::<Reply>(31,&[r#"{"response":{"status":65535,"body":"a"}}"#,r#"{"failed":"b"}"#],&mut rng,n);
    exercise::<Read>(32,&[r#"{"texts":"b"}"#,r#"{"style":{"test_id":"x","property":"y"}}"#],&mut rng,n);
    exercise::<Seen>(33,&[r#"{"texts":{"texts":["a"],"test_id":"x"}}"#,r#"{"style":{"test_id":"x","property":"y"}}"#],&mut rng,n);
    exercise::<Op>(34,&[r#""read""#,r#"{"input":{"scenario":"a","input":"back"}}"#,r#"{"tick":{"wait_ms":1}}"#],&mut rng,n);
    exercise::<Said>(35,&[r#"{"edited":{"design":"d","copies":[["a","kept"]]}}"#,r#"{"ticked":{"started":[],"finished":[],"running":0}}"#],&mut rng,n);
    exercise::<Code>(36,&[r#""live-bound""#,r#""edit""#,r#"{"unknown":null}"#],&mut rng,n);
    for depth in [512,1000,5000,20000,40000] {
        let s=format!(r#"{{"live":4,"refreshes":2,"x":{}0{}}}"#,"[".repeat(depth),"]".repeat(depth));
        let mut out=[0;128];
        assert!(check::<Bounds>(14,s.as_bytes(),&mut out,1));
        let start=Instant::now();
        for _ in 0..16 { assert_eq!(ffi::st_codec(14,s.as_bytes(),&mut out).unwrap(),24); }
        println!("depth {depth} {}",start.elapsed().as_nanos()/16);
    }
}
