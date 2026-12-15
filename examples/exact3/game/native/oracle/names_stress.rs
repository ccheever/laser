fn main() {
    let mut state=0x49f01u32;
    for i in 0..1_000_000 {
        let mut next=||{state=state.wrapping_mul(1103515245).wrapping_add(12345);state>>8};
        let mut dst=[0;133];
        let mut buf=[0;140];
        let len=(next()%70) as usize;
        let alphabet=b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-._/\0";
        for b in &mut buf[..len] {*b=alphabet[next()as usize%alphabet.len()];}
        let name=std::str::from_utf8(&buf[..len]).unwrap();
        let file=file_name(name);
        let n=native::gn_file_name(name.as_bytes(),&mut dst).unwrap() as usize;
        assert_eq!(&dst[..n],if valid_name(name).is_ok(){file.as_bytes()}else{b""},"{name:?}");
        let mut data=file.into_bytes();
        if i%2==0 {let at=next()as usize%data.len();data[at]=next()as u8;}
        if i%3==0 {data.truncate(next()as usize%data.len());}
        let n=native::gn_logical_name(&data,&mut dst).unwrap() as usize;
        let rust=std::str::from_utf8(&data).ok().and_then(|s|logical_name(OsStr::new(s)));
        assert_eq!(rust.as_deref().unwrap_or("").as_bytes(),&dst[..n],"{data:?}");
        let raw=String::from_utf8_lossy(data.get(5..).unwrap_or_default());
        let code=native::gn_reload_decode(raw.as_bytes(),&mut dst).unwrap();
        match decode_hex(&raw) {
            Ok(bytes)=>{assert_eq!(code,0,"{raw}");assert_eq!(bytes,&dst[..raw.len()/2],"{raw}");}
            Err(e)=>assert_eq!(e,if code==1{"odd-length hex string".to_string()}else{format!("invalid hex byte: {}",code-2)},"{raw}")
        }
    }
    println!("1000000 names, 1000000 files, 1000000 reload hex");
}
