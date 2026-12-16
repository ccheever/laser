fn test_owner(_:bool) {
    let mut k=fresh();
    assert!(k.cache(0,0,6,1,1,2,false,4,&[]).unwrap());
    assert!(k.keys(0,&[0,1,3,4]).unwrap());
    // A missing tail key drives the inclusive mutant past the last row.
    assert!(!k.safe(0,5).unwrap());
}
