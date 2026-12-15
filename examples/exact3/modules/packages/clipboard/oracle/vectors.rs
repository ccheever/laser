use exact_pkg_clipboard::*;
use serde_json::{json,Value};

fn main(){
    let fixtures:Value=serde_json::from_str(include_str!("../vectors/sanitize.json")).unwrap();
    images(&fixtures);
    println!("{}",json!(["identity",PACKAGE_ID,"writeText"]));
    println!("{}",json!(["limit",MAX_CLIPBOARD_BYTES]));
    println!("{}",json!(["schema",serde_json::to_string(&schema()).unwrap()]));
    let mut inputs=vec![vec![],b"123456789".to_vec(),(0..=255).collect()];
    for p in fixtures["png"].as_array().unwrap() {
        for c in p["chunks"].as_array().unwrap(){
            let mut v=c[0].as_str().unwrap().as_bytes().to_vec();
            let hex=c[1].as_str().unwrap();
            v.extend((0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()));
            inputs.push(v);
        }
    }
    let mut seed=817u32;
    for n in [1,4,7,31,128]{
        inputs.push((0..n).map(|_|{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223); (seed>>24) as u8}).collect());
    }
    inputs.sort(); inputs.dedup();
    for v in inputs{println!("{}",json!(["crc",v,crc32_ieee(&v)]));}
}
fn hex(s:&str)->Vec<u8>{(0..s.len()).step_by(2).map(|i|u8::from_str_radix(&s[i..i+2],16).unwrap()).collect()}
fn chunk(kind:&[u8],data:&[u8])->Vec<u8>{
    let mut v=(data.len() as u32).to_be_bytes().to_vec();
    v.extend(kind);v.extend(data);
    v.extend(crc32_ieee(&v[4..]).to_be_bytes());v
}
fn png(v:&[u8]){
    use SanitizeError::*;
    let mut detail=0;
    let mut status=0;
    let answer=sanitize_png(v).unwrap_or_else(|e|{
        status=ffi::ExactClipboardStatus::of(&e) as i32;
        if let InvalidChunkType{chunk_type}|BadChunkCrc{chunk_type}|UnknownCriticalChunk{chunk_type}=e{
            detail=u32::from_le_bytes(chunk_type)
        }
        vec![]
    });
    println!("{}",json!(["png",v,status,detail,answer]));
}
fn images(fixtures:&Value){
    let sig=b"\x89PNG\r\n\x1a\n";
    for p in fixtures["png"].as_array().unwrap(){
        let mut v=p["signature"].as_str().map_or(sig.to_vec(),hex);
        for c in p["chunks"].as_array().unwrap(){
            v.extend(chunk(c[0].as_str().unwrap().as_bytes(),&hex(c[1].as_str().unwrap())));
            if c[2]=="bad-crc"{*v.last_mut().unwrap()^=1}
        }
        v.extend(hex(p["trailing"].as_str().unwrap_or("")));
        v.truncate(v.len()-p["truncate"].as_u64().unwrap_or(0) as usize);
        png(&v);
    }
    png(&[sig.as_slice(),b"\xff\xff\xff\xffIHDR\0\0\0\0"].concat());
    let mut image=sig.to_vec();
    for name in ALLOWED_PNG_CHUNKS.iter().filter(|&&n|n!=*b"IEND"){image.extend(chunk(name,b""))}
    for name in [b"zzzz",b"azAZ",b"IEND"] {image.extend(chunk(name,b""))}
    png(&image);
    for n in 0..=22 {png(&image[..n]);}
    for x in b"@AZ[\x60az{"{
        let mut i=image[..20].to_vec();i.extend(chunk(&[*x,b'a',b'z',b'Z'],b""));png(&i)
    }
}
