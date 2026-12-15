
pub(crate) fn sc_drive_message(code:u32,tick:u64,left:&str,right:&str)->String{
    let mut bytes=vec![0;128+left.len()+right.len()];
    let n=scenario_k::sc_drive_message(code,tick,left.as_bytes(),right.as_bytes(),&mut bytes).unwrap();
    assert_ne!(n,u32::MAX);
    bytes.truncate(n as usize);
    String::from_utf8(bytes).unwrap()
}
