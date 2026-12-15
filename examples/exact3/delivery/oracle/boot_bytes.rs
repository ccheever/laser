use super::{common::*,literal};
pub fn vector(data:&[u8]){
    let b:serde_json::Value=serde_json::from_slice(data).unwrap();
    let mut v=[0u64;30];
    let mut digests=[0;192];
    for (i,key) in ["rv","tv","tf","q","id","n","s","st","epoch"].iter().enumerate(){
        v[i]=b[key].as_u64().unwrap_or_else(||b[key].as_bool().unwrap() as u64);
    }
    for (i,key) in ["o","b"].iter().enumerate(){
        digests[i*32..i*32+32].copy_from_slice(&exact_delivery::decode_hex(b[key].as_str().unwrap()).unwrap());
    }
    if let Some(id)=b["fr"].as_u64(){v[9]=1;v[10]=id;}
    let p=&b["p"];
    if !p.is_null(){
        v[12]=p["id"].as_u64().unwrap();
        let s=&p["stage"];
        if s=="Closed" {v[11]=3;}
        if let Some(obj)=s.get("PreFirstPixel"){
            v[11]=1;
            v[13]=obj["armed"].as_bool().unwrap() as u64;
            v[14]=obj["crashed"].as_bool().unwrap() as u64;
        }
        if let Some(obj)=s.get("PostFirstPixel"){
            v[11]=2;
            v[14]=obj["crashed"].as_bool().unwrap() as u64;
            v[15]=obj["first_pixel_ms"].as_u64().unwrap();
        }
    }
    for (r,i,start) in [(&b["a"],16,64),(&b["h"],23,128)]{
        if r.is_null(){continue;}
        v[i]=1;
        v[i+1]=r["i"].as_u64().unwrap();
        for j in 0..3{v[i+2+j]=r["s"][j].as_u64().unwrap();}
        v[i+5]=r["el"].as_u64().unwrap();
        v[i+6]=r["ml"].as_u64().unwrap();
        for (off,key) in [(start,"d"),(start+32,"e")]{
            digests[off..off+32].copy_from_slice(&exact_delivery::decode_hex(r[key].as_str().unwrap()).unwrap());
        }
    }
    let len=data.iter().rposition(|b|*b!=32).unwrap()+1;
    let words=v.into_iter().flat_map(u64::to_le_bytes).collect::<Vec<_>>();
    println!("del_expect_encoded(fields: {},digests: {},expected: {})",literal(&words),literal(&digests),literal(&data[..len]));
}

pub fn replay(){
    let f=Fixture::new();
    let mut s=f.open();
    vector(&f.record());
    f.install(&mut s,1,&[("plan",b"x")]);
    vector(&f.record());
    let id=s.begin_launch(SCHEMA).unwrap().boot_id.unwrap();
    vector(&f.record());
    s.mark_first_pixel(id,123).unwrap();
    vector(&f.record());
    s.mark_clean_exit(id).unwrap();
    vector(&f.record());
    super::boot::run_max();
}
