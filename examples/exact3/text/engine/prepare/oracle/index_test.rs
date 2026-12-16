fn test_owner(extra: bool) {
    let mut k=fresh();
    assert!(!k.issue(0,u32::MAX).unwrap());
    assert!(k.issue(0,7).unwrap());
    assert!(!k.issue(0,8).unwrap());
    assert!(!k.settle(0,6,8,true).unwrap());
    assert!(!k.settle(0,6,8,false).unwrap());
    assert!(!k.settle(0,7,u32::MAX,false).unwrap());
    assert!(k.settle(0,7,0,true).unwrap());
    assert!(!k.settle(0,7,8,false).unwrap());
    assert!(k.issue(0,8).unwrap());
    assert!(k.settle(0,8,1,false).unwrap());
    assert!(!k.settle(0,8,1,false).unwrap());
    assert_eq!(k.atomic(0,0,3,1,2,3,0,1,-96,2,1,true).unwrap(),(-1.5f64).to_bits());
    assert_eq!(k.atomic(0,2,5,1,2,3,1,2,64,2,1,false).unwrap(),u64::MAX);
    let mut k=fresh();
    assert_eq!(k.header(0,0).unwrap(),2);
    for (i,c) in b"a \t  b".iter().enumerate(){
        assert!(k.cell(0,i as u32,*c as u32,22,1,1).unwrap());
    }
    assert_eq!(k.trim(0,3,1,true).unwrap(),(5<<32)+1);
    assert_eq!(k.trim(0,3,2,false).unwrap(),(3<<32)+3);
    assert_eq!(k.trim(0,6,0,true).unwrap(),(6<<32)+6);
    assert_eq!(k.trim(0,7,0,true).unwrap(),u64::MAX);
    assert_eq!(k.trim(0,0,0,true).unwrap(),0);
    assert!(!k.keys(0,&[]).unwrap());
    assert!(!k.cache(0,0,2,1,1,4,false,0,&[]).unwrap());
    assert!(k.cache(0,0,6,1,1,2,false,4,&[]).unwrap());
    assert!(k.keys(0,&[0,1]).unwrap());
    assert!(k.keys(0,&[3,4]).unwrap());
    for (i,expected) in [true,false,false,true,false,false,true].into_iter().enumerate() {
        assert_eq!(k.safe(0,i as u64).unwrap(),expected);
    }
    assert_eq!(k.header(0,6).unwrap(),3);
    assert_eq!(k.header(0,7).unwrap(),2);
    assert!(k.cell(0,6,32,0,0,255).unwrap());
    assert!(k.cache(0,6,9,1,1,1,true,0,&[]).unwrap());
    assert!(k.keys(0,&[6,7,8]).unwrap());
    assert!(k.safe(0,6).unwrap());
    assert!(!k.safe(0,7).unwrap());
    assert_eq!(k.header(0,9).unwrap(),1);
    assert!(k.cache(0,9,80,1,1,3,false,0,&[2,4]).unwrap());
    assert!(k.keys(0,&(9..80).collect::<Vec<_>>()).unwrap());
    assert!(k.safe(0,10).unwrap() && k.safe(0,75).unwrap() && !k.safe(0,76).unwrap());
    assert!(k.cache(0,81,82,1,1,1,false,0,&[]).unwrap());
    assert_eq!(k.header(0,82).unwrap(),0);
    assert!(!k.cache(0,81,82,1,1,0,false,0,&[]).unwrap());
    assert!(!k.cell(0,6,32,0,0,1).unwrap());
    assert!(!k.cell(0,7,32,23,1,1).unwrap());
    let mut k=fresh();
    assert!(k.cache(0,0,1,2,1,0,false,0,&[]).unwrap());
    assert_eq!(k.header(0,1).unwrap(),2);
    assert_eq!(k.hyphen(0,0,1,3,&[0.5,-1.],false).unwrap(),(-0.5f64).to_bits());
    assert_eq!(k.hyphen(0,0,1,3,&[3.],true).unwrap(),2.5f64.to_bits());
    assert_eq!(k.hyphen(0,1,2,0,&[],true).unwrap(),(-0.0f64).to_bits());
    assert_eq!(k.hyphen(0,2,3,4,&[],true).unwrap(),u64::MAX);
    assert_eq!(k.hyphen(0,2,2,1,&[],true).unwrap(),u64::MAX);
    assert_eq!(k.point(0,7,4,0).unwrap(),u64::MAX);
    assert_eq!(k.point(0,7,3,0).unwrap(),(3<<32)+7);
    assert_eq!(k.point(0,7,1,1).unwrap(),(1<<32)+7);
    assert_eq!(k.point(0,6,2,2).unwrap(),u64::MAX);
    assert_eq!(k.point(0,1<<32,0,2).unwrap(),u64::MAX);
    let mut count=0;
    for row in rows(include_bytes!("tables.bin")) {
        let mut k=fresh();
        for (i,b) in row[3..].chunks_exact(6).enumerate() {
            assert_eq!(k.point(0,b[0] as u64,b[1],i as u32).unwrap(),(b[1] as u64)<<32|b[0] as u64);
        }
        count+=1;
    }
    assert_eq!(count,56);
    if extra {
        for n in 1..=256 {
            let mut k=fresh();
            assert!(k.cache(0,0,n,0,0,3,false,0,&[0x5555555555555555;4]).unwrap());
            assert!(k.keys(0,&(0..n).collect::<Vec<_>>()).unwrap());
            for byte in 0..=n {
                assert_eq!(k.safe(0,byte as u64).unwrap(),byte==n||byte%2==0);
            }
        }
    }
}
