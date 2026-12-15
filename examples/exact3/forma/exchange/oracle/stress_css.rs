fn main(){
    let mut seed=9143u32;
    let mut next=|| {seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);(seed>>8) as usize};
    let mut text=vec![0u8;5000];
    let mut lines=vec![0u32;5001];
    let mut marks=lines.clone();
    let mut decl=lines.clone();
    let mut deep=vec![0u32;20004];
    let mut dst=vec![0u8;65536];
    let mut count=0;
    for i in 0..1_000_000{
        let s=styles(i,&mut next);
        let n=k::forma_strip_comments(s.as_bytes(),&mut text,&mut lines).unwrap() as usize;
        assert_eq!(&text[..n],import::strip_comments(&s).as_bytes(),"{i} {s:?}");
        let p=k::forma_css_read(&text[..n],&lines,&mut marks,&mut decl,&mut deep,&mut dst).unwrap() as usize;
        let (blocks,errors)=import::css_read(&s);
        assert!(p<=dst.len(),"{i} {s:?} {p}");
        assert_eq!(&dst[..p],encode_blocks(&blocks,&errors),"{i} {s:?}");
        count+=1
    }
    println!("{count}");
}
