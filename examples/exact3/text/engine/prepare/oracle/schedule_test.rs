fn test_owner(extra:bool) {
    let mut k=fresh();
    assert!(!k.resume(0).unwrap());
    assert_eq!(k.charge(0,256,1,true).unwrap(),u32::MAX);
    assert_eq!(k.charge(0,255,1,false).unwrap(),255);
    assert_eq!(k.charge(0,255,1,true).unwrap(),256);
    assert_eq!(k.charge(0,0,1,true).unwrap(),u32::MAX);
    assert!(k.resume(0).unwrap());
    assert_eq!(k.charge(0,0,255,true).unwrap(),255);
    assert_eq!(k.charge(0,255,256,true).unwrap(),511);
    assert!(k.resume(0).unwrap());
    assert_eq!(k.front(0,0,257).unwrap(),u64::MAX);
    assert_eq!(k.front(0,1,257).unwrap(),u64::MAX);
    assert_eq!(k.front(0,1,0).unwrap(),0);
    assert_eq!(k.front(0,0,0).unwrap(),u64::MAX);
    assert!(!k.commit(0,1,256).unwrap());
    assert!(!k.commit(0,0,255).unwrap());
    assert!(k.commit(0,0,256).unwrap());
    assert_eq!(k.front(0,0,256).unwrap(),(1<<32)+1);
    assert!(k.commit(0,1,256).unwrap());
    assert!(!k.commit(0,1,256).unwrap());
    assert_eq!(k.front(0,0,0).unwrap(),u64::MAX);
    let mut seen=0;
    for row in rows(include_bytes!("jobs.bin")) {
        if row[0]!=4 {continue;}
        let mut k=fresh();
        let mut full=row[1].saturating_sub(1)/256;
        let tail=row[1]-full*256;
        let mut pages=0;
        loop {
            let request=k.front(0,full,tail).unwrap();
            assert_eq!(request as u32,pages);
            assert!(k.commit(0,pages,if full==0 {tail} else {256}).unwrap());
            pages+=1;
            if request>>32==1 {break;}
            full-=1;
        }
        assert_eq!(if pages<=8 {0} else {pages+1},row[2]);
        seen+=1;
    }
    assert_eq!(seen,9);
    if extra {
        for start in 0..=255 {
            for n in 0..=512 {
                let charge=k.charge(0,start,n,true).unwrap();
                let due=start+n>=256;
                assert_eq!(charge,((start+n)&255)+256*(due as u32));
                assert_eq!(k.resume(0).unwrap(),due);
            }
        }
    }
}
