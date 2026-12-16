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

#[test]
fn generated_table(){
    use crate::{k,ShaderKey,ShaderKeys,Selection,Row};
    let mut keys=ShaderKeys::default();
    let mut bytes=[0;512];
    let mut at=k::rc_bundle_begin(3,&mut bytes).unwrap() as usize;
    for (name,words,source) in [("a",vec![255],"x"),("a",vec![256],"y"),("🌌",vec![],"")]{
        let row=Row::new(ShaderKey([at as u8;32]),source);
        assert_eq!(k::rc_text_digest(source.as_bytes()).unwrap(),row.text);
        at+=k::rc_bundle_append(name.as_bytes(),&words,&row.key.0,row.text,&mut bytes[at..]).unwrap() as usize;
        keys.0.insert(Selection{name:name.into(),words},row);
    }
    assert_eq!(&bytes[..at],keys.encode());
    for end in 0..=at+1 {
        let s=&bytes[..end];
        let tail=ShaderKeys::decode(s).ok().map_or(0,|(_,tail)|end-tail.len());
        assert_eq!(k::rc_bundle_end(s).unwrap() as usize,tail);
    }
}
