fn expressions<'t>(text: &'t str, is_token: &dyn Fn(&str) -> bool) -> Vec<&'t str> {
    let hits:Vec<_>=words(text).filter(|w|is_token(w))
        .map(|w|u32::try_from(w.as_ptr() as usize-text.as_ptr() as usize).unwrap()).collect();
    let mut ranges=vec![0; text.len()+1];
    let n=crate::ffi::cl_theme_scan_expressions(text.as_bytes(),&hits,&mut ranges).unwrap();
    if n==u32::MAX-1 {panic!("start byte index is not a char boundary");}
    assert_ne!(n,u32::MAX);
    ranges[..2*n as usize].chunks_exact(2).map(|r|&text[r[0] as usize..(r[0]+r[1]) as usize]).collect()
}
