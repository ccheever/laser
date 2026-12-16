#[test]
fn generated_names(){
    let mut s=String::new();
    let mut seed=1667u32;
    let mut why=[0u8;256];
    for i in 0..1_000_000 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        s.clear();
        let base=["vulkan","macos","ios","ios-sim","", "🦀"][(seed%6) as usize];
        s.push_str(base);
        if i%7!=0 {
            s.extend(char::from_u32(seed%0x110000));
            if i%3==0 {s.push('\0');}
            if i%5==0 {s.insert(0,'+');}
        }
        let tag=crate::k::gb_parse(s.as_bytes(),&mut why).unwrap();
        match crate::TargetKind::parse(&s) {
            Ok(t)=>assert_eq!(tag,t as u64,"{i} {s:?}"),
            Err(text)=>{
                assert_eq!(tag>>32,1,"{i} {s:?}");
                assert_eq!(&why[..tag as u32 as usize],text.as_bytes(),"{i} {s:?}")
            }
        }
    }
}
