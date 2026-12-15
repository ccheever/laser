
    let mut data=[0i32; 5500];
    let used=usize::try_from(crate::lc::lc_blocks_viewport_cases(&mut data).unwrap()).unwrap();
    let data=&data[..used];
    let mut at=1;
    let mut cases=Vec::new();
    for _ in 0..data[0] {
        let length=usize::try_from(data[at]).unwrap();
        at+=1;
        let name=String::from_utf8(data[at..at+length].iter().map(|&x| u8::try_from(x).unwrap()).collect()).unwrap();
        at+=length;
        let size=usize::try_from(data[at]).unwrap();
        at+=1;
        let mut offset=0;
        let root=crate::lc_generator::read(&data[at..at+size],&mut offset);
        assert_eq!(offset,size);
        at+=size;
        cases.push((name,root));
    }
    assert_eq!(at,used);
    cases
