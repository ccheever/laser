fn scan(l:&str)->(i32,Option<usize>){
    let mut r=[0;2];
    assert_eq!(crate::fe::cli_history_scan(l.as_bytes(),&mut r),Ok(2));
    (r[0] as i32,(r[1]!=u32::MAX).then_some(r[1] as usize))
}
fn border(row:&str)->bool{
    crate::fe::cli_history_overlap(row.as_bytes(),b"border").unwrap()==1
}
fn overlap(a:&str,b:&str)->bool{
    crate::fe::cli_history_overlap(a.as_bytes(),b.as_bytes()).unwrap()==1
}
