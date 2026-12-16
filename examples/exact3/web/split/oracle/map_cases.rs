// The producer's flat map may contain arbitrary content bytes. Vary
// path order, duplicate names, truncation, invalid keys and capacity.
fn map_cases(mut next: impl FnMut()->usize) -> [usize;5] {
    use host::{Files,flat};
    let mut counts=[0usize;5];
    let mut dst=[0u8;512];
    for i in 0..1_000_000 {
        let mut list=Vec::new();
        let mut expected=Files::new();
        for _ in 0..1+next()%4 {
            let key=format!("{}{}",["β","a","/","🗒"][next()%4],next()%7);
            let bytes=(0..next()%28).map(|_|next() as u8).collect::<Vec<_>>();
            list.extend(flat(&Files::from([(key.clone(),bytes.clone())])));
            expected.insert(key,bytes);
        }
        let class=i%5;
        let answer=flat(&expected);
        let cap=if class==1 {answer.len()-1} else {answer.len()};
        let result=match class {
            1=>-1,
            2=>{list[4]=255;-2},
            3=>{list.pop();-3},
            4=>{list[3]=255;-3},
            _=>answer.len() as i64
        };
        dst[cap]=0x5a;
        let got=ffi::web_split_files(&list,b"",&[],&[],&mut dst[..cap]).unwrap();
        assert_eq!(got,result,"file map {i}");
        assert_eq!(dst[cap],0x5a);
        if got>=0 { assert_eq!(&dst[..cap],&answer); }
        counts[class]+=1;
    }
    counts
}
