include!("origin.rs");
fn main() {
    let mut state=SesOriginPage::default();
    let mut stack=[0;135];
    let bytes=vec![32u8;65536];
    let mut dst=vec![0u8;65536];
    let prefix=br#"{"padding":"           "#;
    assert_eq!(ses_origin_page(&mut state,&mut stack,prefix,false,&mut dst).unwrap(),1);
    let mut count=state.at as u64;
    while count<=u32::MAX as u64 {
        assert_eq!(ses_origin_page(&mut state,&mut stack,&bytes,false,&mut dst).unwrap(),1);
        assert!(state.at>0);
        count+=state.at as u64;
    }
    assert_eq!(state.column,count);
    let tail=br#"","app":{"id":"done"}}"#;
    assert_eq!(ses_origin_page(&mut state,&mut stack,tail,true,&mut dst).unwrap(),0);
    assert_eq!(&dst[..state.emitted as usize],b"done");
    println!("{}",state.column);
}
