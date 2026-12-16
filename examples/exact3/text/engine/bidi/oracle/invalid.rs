// Invalid text is outside the &str ABI. Compare each underlying byte entry
// against Rust's UTF-8 admission before an owner can publish anything.
fn main() {
    let mut d=te_direction::host::Session::new(1).unwrap();
    let mut c=te_css::host::Session::new(1).unwrap();
    let mut state=0x94ac2387u32;
    let mut count=0;
    for i in 0..1_000_000 {
        state=state.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut data=state.to_le_bytes().to_vec();
        data.push(i as u8);
        data.extend_from_slice([&[0xff][..],&[0xed,0xa0,0x80],&[0xc0,0x80],&[0xf4,0x90,0x80,0x80],&[0xe2,0x82]][i%5]);
        assert!(std::str::from_utf8(&data).is_err());
        assert_eq!(engine_k::te_css_breaks(&data).unwrap(),-1,"{data:?}");
        d.create(0).unwrap();
        assert!(d.start(0,&data,data.len() as u64,if i%2==0 {0}else{2},255,true,false,false,0).unwrap());
        assert_eq!(d.poll(0,&data).unwrap(),-1,"{data:?}");
        assert!(!d.summary(0,&mut [0;3]).unwrap());
        d.destroy(0).unwrap();
        c.create(0).unwrap();
        assert!(c.begin(0,0,data.len().try_into().unwrap(),1,false,0,&[u32::MAX,u32::MAX,63]).unwrap());
        assert!(!c.text(0,&data,&[0;5]).unwrap(),"{data:?}");
        assert_eq!(c.count(0).unwrap(),-1);
        c.destroy(0).unwrap();
        c.create(0).unwrap();
        let mut offsets=[0;2];
        let mut output=[0;9];
        let size=data.len() as u64;
        assert_eq!(c.stream(0,size,&[],&[],&[0;5],&mut offsets,&mut output).unwrap(),2);
        loop {
            let [x,y]=offsets;
            let code=c.stream(0,size,&data[x as usize..],&data[y as usize..],&[0;5],&mut offsets,&mut output).unwrap();
            if code==-1{break}
            assert_eq!(code,1,"{data:?}");
        }
        c.destroy(0).unwrap();
        count+=1;
    }
    println!("{count}");
}
