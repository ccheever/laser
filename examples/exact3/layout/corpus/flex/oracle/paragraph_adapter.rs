fn document(code:&str,width:u16,mode:usize,rtl:bool)->Node{
    let mut w=vec![0;128+64*code.len()];
    let mut dst=vec![0;128+48*code.len()];
    let n=crate::lc::lc_flex_paragraph(code.as_bytes(),width.into(),mode as u64,rtl,&mut w,&mut dst).unwrap();
    match n {
        -2=>panic!("called `Option::unwrap()` on a `None` value"),
        -3=>assert_eq!(w[2],1),
        -4=>panic!("index out of bounds: the len is 6 but the index is {mode}"),
        -1=>panic!("draw storage exhausted"),
        _=>()
    }
    crate::lc_generator::read(&dst[..usize::try_from(n).unwrap()],&mut 0)
}
