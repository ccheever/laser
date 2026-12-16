fn test_owner(extra:bool) {
    let mut count=0;
    for row in rows(include_bytes!("readers.bin")) {
        if row[0]!=0 {continue;}
        let mut k=fresh();
        for pair in row[6..].chunks_exact(2) {
            assert!(k.add(0,pair[1],pair[0],3,1.).unwrap());
        }
        assert_eq!(k.find(0,row[3],row[2],row[4]).unwrap(),row[5]);
        count+=1;
    }
    assert!(count>100);
    let mut k=fresh();
    assert!(!k.add(0,0,2,4,0.).unwrap());
    assert!(k.add(0,0,2,3,2.).unwrap());
    assert_eq!(k.find(0,1,0,2).unwrap(),1);
    assert_eq!(k.find(0,0,2,1).unwrap(),1);
    assert!(!k.changed(0,0).unwrap());
    assert!(k.level(0,0,1,1).unwrap());
    assert!(k.level(0,0,1,255).unwrap());
    assert!(k.changed(0,1).unwrap());
    assert!(!k.changed(0,2).unwrap());
    assert!(!k.level(0,0,1,127).unwrap());
    assert_eq!(k.scan(0,0,1,4,5,7,32).unwrap(),(7<<32)|32);
    assert_eq!(k.scan(0,1,4,5,5,2,8<<24|0xfffc).unwrap(),(2<<32)|(1<<24)|0xfffc);
    assert_eq!(k.scan(0,4,5,5,6,0,1<<24|10).unwrap(),(2<<24)|10);
    assert_eq!(k.scan(0,6,7,6,7,0,32).unwrap(),u64::MAX);
    assert_eq!(k.scan(0,5,6,6,7,0,9<<24).unwrap(),u64::MAX);
    let mut k=fresh();
    assert_eq!(k.cluster(0,0).unwrap(),u64::MAX);
    assert!(!k.run(0,0,1,0,4,0).unwrap());
    assert!(!k.run(0,0,0,0,2,0).unwrap());
    assert!(k.run(0,1,7,6,3,0).unwrap());
    assert_eq!(k.cluster(0,0).unwrap(),(1<<32)+1);
    let mut k=fresh();
    assert!(k.run(0,3,6,6,0,1).unwrap());
    assert_eq!(k.cluster(0,0).unwrap(),u64::MAX);
    for b in 1..=if extra {512} else {16} {
        let mut k=fresh();
        let keys:Vec<_>=(1..513).step_by(3).collect();
        assert!(k.run(0,1,513,b,1,keys.len() as u32).unwrap());
        let mut key=0;
        let mut seen=0;
        loop {
            let v=k.cluster(0,key).unwrap();
            if v>>32!=0 {
                assert_eq!(v,(1<<32)+(1+(b-1)/3*3)as u64);
                break;
            }
            seen+=1;
            assert!(seen<=8);
            key=keys[v as usize];
        }
    }
}
