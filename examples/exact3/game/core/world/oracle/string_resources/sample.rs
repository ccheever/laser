#[allow(dead_code, unused_imports)]
mod gc { include!(env!("GC_ABI")); }

fn next(r:&mut u64) -> u64 {
    *r ^= *r<<13;
    *r ^= *r>>7;
    *r ^= *r<<17;
    *r
}

fn main() {
    let mut random=0x9bba_7821_a78c_318du64;
    let mut counts=[0u32;2];
    let mut writer=Writer::new();
    for i in 0..1048576 {
        let mut bytes=[0u8;64];
        for word in bytes.chunks_exact_mut(8) {
            word.copy_from_slice(&next(&mut random).to_le_bytes());
        }
        let mut size=(next(&mut random)%65) as usize;
        match i%4 {
            0 => for b in &mut bytes { *b &= 127; },
            1 => {
                let mut text=String::new();
                for _ in 0..(size/4) {
                    let cp=(next(&mut random)%0x110000) as u32;
                    text.push(char::from_u32(cp).unwrap_or('\u{fffd}'));
                }
                size=text.len();
                bytes[..size].copy_from_slice(text.as_bytes());
            }
            2 => { size=1+(size%64); bytes[0]=0xff; }
            _ => {}
        }
        let input=&bytes[..size];
        let value=std::str::from_utf8(input);
        counts[usize::from(value.is_ok())]+=1;
        writer.clear();
        writer.bool(value.is_ok());
        if let Ok(text)=value { AnyResource::encode(&Label(text.to_owned()),&mut writer); }
        let expected=writer.as_bytes();
        let mut digest=Hasher::new();
        digest.bytes(expected);
        let mut actual=[0xa5;70];
        let result=gc::gc_str_resource_sample(input,&mut actual).unwrap();
        assert_eq!(result,digest.finish(),"digest at {i}");
        assert_eq!(&actual[..expected.len()],expected,"wire at {i}");
        assert!(actual[expected.len()..].iter().all(|b|*b==0xa5));
    }
    assert!(counts.iter().all(|n|*n>0));
    println!("{{\"seed\":\"0x9bba7821a78c318d\",\"counts\":{counts:?}}}");
}
