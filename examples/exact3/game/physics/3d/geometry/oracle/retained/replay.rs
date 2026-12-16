// Read back the K owner through the generated binding. The caller also
// re-encodes the resulting words against the stock Rust bytes.
fn round_trip(store: &[u32], output: &mut [u32]) {
    let mut bank=bank::host::Session::new(1).unwrap();
    bank.create(0).unwrap();
    let n=store[2] as usize;
    let s=&store[..n];
    let mut short=[0xfeedu32;2];
    assert!(!bank.load(0,&s[..n-1]).unwrap());
    assert_eq!(bank.count(0,1).unwrap(),0);
    assert_eq!(bank.read(0,0,0,&mut short).unwrap(),0);
    assert!(!bank.matches(0,&[]).unwrap());
    assert!(bank.load(0,store).unwrap());
    assert!(!bank.load(0,&[0,0,3]).unwrap());
    assert!(bank.matches(0,s).unwrap());
    assert!(!bank.matches(0,&s[1..]).unwrap());
    assert_eq!(bank.count(0,0).unwrap(),0);
    assert_eq!(bank.read(0,0,1,&mut short).unwrap(),0);
    assert_eq!(bank.read(0,0,0,&mut short).unwrap() as usize,n);
    assert_eq!(short,[0xfeed;2]);
    let mut start=3;
    for kind in 1..=2 {
        let count=s[kind as usize-1];
        assert_eq!(bank.count(0,kind).unwrap(),count);
        for ordinal in 0..count {
            let item=&s[start..];
            let len=if kind==1 {k::p3_hull_words(item[0],item[1],item[2]).unwrap()}
                    else {k::p3_mesh_words(item[0],item[1]).unwrap()} as usize;
            output[..len].fill(0xfeed);
            assert_eq!(bank.read(0,kind,ordinal.into(),&mut output[..len-1]).unwrap() as usize,len);
            assert!(output[..len].iter().all(|v|*v==0xfeed));
            assert_eq!(bank.read(0,kind,ordinal.into(),&mut output[..len]).unwrap() as usize,len);
            assert_eq!(&output[..len],&item[..len]);
            start+=len;
        }
        for i in [u64::from(count),1u64<<32,u64::MAX] {
            assert_eq!(bank.read(0,kind,i,&mut short).unwrap(),0);
        }
    }
    assert_eq!(start,n);
    assert_eq!(bank.read(0,0,0,&mut output[..n]).unwrap() as usize,n);
    assert_eq!(&output[..n],s);
    output[0]^=1;
    assert!(!bank.matches(0,&output[..n]).unwrap());
    output[0]^=1;
}
