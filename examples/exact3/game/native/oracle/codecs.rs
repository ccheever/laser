fn hex(s:&[u8])->String {
    if s.is_empty(){return "-".into()}
    s.iter().map(|b|format!("{b:02x}")).collect()
}
fn parts(bytes:&[u8]){
    match kept_parts(bytes){
        Ok((s,p))=>println!("parts {} 0 {} {} {}",hex(bytes),25,25+s.len(),25+s.len()+p.len()),
        Err(e)=>println!("parts {} {}",hex(bytes),if e.contains("another format"){1}else{2})
    }
}
fn main(){
    for (w,h) in [(0,0),(0,1),(1,0),(1,1),(2,3),(4,2),(3,3)]{
        let data:Vec<_>=(0..4*w*h).map(|i|(i*109+23)as u8).collect();
        for flip in [false,true]{
            println!("png {w} {h} {flip} {} {}",hex(&data),hex(&png(&data,[w,h],flip)));
        }
    }
    for (s,p) in [(0,0),(0,1),(1,0),(3,5),(17,1),(1,17)]{
        let save=vec![255;s];
        let prefs=vec![128;p];
        let mut bytes=envelope(&save,&prefs);
        println!("envelope {} {} {}",hex(&save),hex(&prefs),hex(&bytes));
        parts(&bytes);
        bytes.push(255);
        parts(&bytes);
    }
    let bytes=envelope(b"abc",b"de");
    for i in 0..bytes.len(){parts(&bytes[..i]);}
    for i in 0..25 {
        let mut bad=bytes.clone();
        bad[i]^=128;
        parts(&bad);
    }
    for i in [9,17]{
        let mut bytes=bytes.clone();
        bytes[i..i+8].copy_from_slice(&u64::MAX.to_le_bytes());
        parts(&bytes[..i+8]);
        parts(&bytes);
    }
}
