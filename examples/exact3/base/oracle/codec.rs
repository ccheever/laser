use base64::{Engine, engine::general_purpose::STANDARD};
fn main() {
    for token in [b"aaA=", b"aaB=", b"aaC=", b"aaD="] {
        let mut dst = [0; 2];
        let n = base_decode64(token, &mut dst).unwrap();
        match STANDARD.decode(token) {
            Ok(expected) => assert_eq!((n, &dst[..]), (2, expected.as_slice())),
            Err(_) => assert_eq!(n, -2, "{token:?}"),
        }
    }
    let mut g = Seed(48574513);
    for i in 0..4096 {
        let a = g.bytes(i % 257);
        let h: String = a.iter().map(|b| format!("{b:02x}")).collect();
        let b = STANDARD.encode(&a);
        let mut tmp = [0; 520];
        for (encode, decode, expected) in [
            (
                base_hex as fn(&[u8], &mut [u8]) -> Result<i64, LaserError>,
                base_unhex as fn(&[u8], &mut [u8]) -> Result<i64, LaserError>,
                h.as_bytes(),
            ),
            (base_encode64, base_decode64, b.as_bytes()),
        ] {
            let n = expected.len();
            tmp.fill(42);
            assert_eq!(encode(&a, &mut tmp).unwrap(), n as i64);
            assert_eq!(&tmp[..n], expected);
            assert_eq!(tmp[n], 42);
            assert_eq!(decode(expected, &mut tmp).unwrap(), a.len() as i64);
            assert_eq!(&tmp[..a.len()], a);
            if n != 0 {
                assert_eq!(encode(&a, &mut tmp[..n - 1]).unwrap(), -1);
                assert_eq!(decode(expected, &mut tmp[..a.len() - 1]).unwrap(), -1);
            }
        }
        let mut data = b.into_bytes();
        if data.is_empty() || i % 5 == 0 {
            data.push(61);
        } else {
            let j = g.next() as usize % data.len();
            data[j] = g.next() as u8;
        }
        let got = base_decode64(&data, &mut tmp).unwrap();
        match STANDARD.decode(&data) {
            Ok(v) => assert_eq!(&tmp[..got as usize], v),
            Err(_) => assert_eq!(got, -2),
        }
    }
    for i in 0..=65535u16 {
        let s = i.to_le_bytes();
        let val = std::str::from_utf8(&s)
            .ok()
            .and_then(|s| u8::from_str_radix(s, 16).ok());
        let mut buf = [0];
        let n = base_unhex(&s, &mut buf).unwrap();
        if let Some(x) = val {
            assert_eq!((n, buf), (1, [x]));
        } else {
            assert_eq!(n, -2);
        }
    }
    println!("4096 codec traces and 65536 hex pairs");
    let mut count=0;
    for i in 0..1_000_000 {
        let src=g.bytes(i%17);
        let mut h=src.iter().map(|b|format!("{b:02X}")).collect::<String>().into_bytes();
        let mut data=STANDARD.encode(&src).into_bytes();
        for field in [&mut h,&mut data] {
            if i%3==0 {field.push(g.next() as u8);}
            else if i%3==1 && !field.is_empty() {
                let j=g.next() as usize%field.len();
                field[j]=g.next() as u8;
            }
        }
        let mut dst=[0;40];
        let v:Option<Vec<u8>>=h.chunks(2).map(|p| {
            if p.len()!=2 {return None;}
            u8::from_str_radix(std::str::from_utf8(p).ok()?,16).ok()
        }).collect();
        let n=base_unhex(&h,&mut dst).unwrap();
        assert_eq!(n,v.as_ref().map_or(-2,|v|v.len() as i64),"{h:?}");
        if let Some(v)=v {assert_eq!(&dst[..v.len()],v,"{h:?}");}
        let n=base_decode64(&data,&mut dst).unwrap();
        let v=STANDARD.decode(&data);
        assert_eq!(n,v.as_ref().map_or(-2,|v|v.len() as i64),"{data:?}");
        if let Ok(v)=v {assert_eq!(&dst[..v.len()],v,"{data:?}");}
        count+=1;
    }
    println!("{count} generated hex and base64 decodes");
    let a = g.bytes(768);
    let mut k = [0; 1024];
    let mut r = k;
    bench(
        "base64_768",
        10000,
        || {
            let n = base_encode64(bb(&a), &mut k).unwrap();
            bb(&k);
            n
        },
        || {
            let n = STANDARD.encode_slice(bb(&a), &mut r).unwrap();
            bb(&r);
            n as i64
        },
    );
}
