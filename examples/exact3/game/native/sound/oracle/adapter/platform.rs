fn platform_message(stage:u32,detail:&str)->String{
    let mut dst=vec![0;detail.len()+192];
    let len=crate::k::ns_platform_error(stage,detail.as_bytes(),&mut dst).unwrap();
    dst.truncate(len as usize);
    String::from_utf8(dst).unwrap()
}
