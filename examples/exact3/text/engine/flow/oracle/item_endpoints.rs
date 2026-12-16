use binding::host::Session;

fn fresh() -> Session {
    let mut s=Session::new(1).unwrap();
    s.create(0).unwrap();
    s
}

#[no_mangle]
pub extern "C" fn test_flow() {
    let mut s=fresh();
    assert!(s.attach(0,17).unwrap());
    assert_eq!(s.append(0,&[9;2049],0,0,2049,false,false).unwrap(),0);
    assert_eq!(s.release(0,17,13,&mut [0;2]).unwrap(),2);
    assert_eq!(s.front_count(0).unwrap(),256);

    let mut s=fresh();
    let mut tag=[0;12];
    tag[0]=8;
    tag[1]=0x2067;
    assert!(s.insert(0,&tag,"\u{2067}".as_bytes(),100,3,9,3).unwrap());
    tag[0]=3;
    tag[1]=1;
    assert!(s.insert(0,&tag,"\u{2060}".as_bytes(),3,2,7,6).unwrap());
    assert!(!s.insert(0,&tag,"\u{2060}".as_bytes(),3,2,7,6).unwrap());

    let m=u32::MAX as u64;
    let mut row=[0;10];
    for (i,(lo,hi,style)) in [(m,0,m),(0,m,0),(5,2,3),(m+1,3,0),(5,m+1,1),(2,2,m+1)].into_iter().enumerate() {
        let mut s=fresh();
        assert!(s.insert(0,&tag,&[],lo,hi,style,3).unwrap());
        assert_eq!(s.wide_rows(0).unwrap(),u32::from(i>=3));
        assert_eq!(s.descriptor(0,0,0,&mut row).unwrap(),i<3);
        let mut span=[0;3];
        assert!(s.spans(0,0,&mut span).unwrap());
        assert_eq!(span,[lo,hi,style]);
    }
}
