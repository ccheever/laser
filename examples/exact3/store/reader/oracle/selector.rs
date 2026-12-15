include!(concat!(env!("S"), "/sel/selector.rs"));
fn crc(b:&[u8],p:u32)->u32 {
    !b.iter().fold(!0u32,|a,&x|(0..8).fold(a^x as u32,|v,_|(v>>1)^if v&1==1{p}else{0}))
}
fn main(){
    let mut x=7u128;
    for _ in 0..64 {
        let mut b=b"ExBS\r\n\x1a\0\x02\0\x04\0".to_vec();
        b.extend(crc(&b,0x82f63b78).to_le_bytes());
        b.extend(x.to_le_bytes());
        b.extend((!x).to_le_bytes());
        b.push(2);
        b.resize(60,0);
        b.extend(crc(&b,0xedb88320).to_le_bytes());
        for i in 0..=65 {
            let mut t=b.clone();
            if i<64 {t[i]^=1;}
            let part=x^u128::from(i==65);
            let mut out=[0xff;32];
            let ok=sr_native_directory(part as u64,(part>>64) as u64,&t,&mut out).unwrap();
            assert_eq!(ok.then(||String::from_utf8(out.to_vec()).unwrap()),exact_store_reader::native_directory(part,&t));
            if !ok {assert_eq!(out,[255;32]);}
        }
        x=x.wrapping_mul(6364136223846793005).wrapping_add(1);
    }
    println!("4224 selectors matched");
}
