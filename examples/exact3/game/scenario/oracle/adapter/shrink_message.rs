fn sc_shrink_message(code:u32,detail:&str)->String{
    let mut dst=vec![0;detail.len()+32];
    let n=scenario_k::sc_shrink_error(code,detail.as_bytes(),&mut dst).unwrap();
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}
