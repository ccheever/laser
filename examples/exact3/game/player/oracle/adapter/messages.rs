fn message(kind:u32,rate:u32,detail:&str)->String {
    // Longest constant part plus the ten digits of a u32 fits in 80 bytes.
    let mut bytes=vec![0;80+detail.len()];
    let n=k::ply_message(kind,rate,detail.as_bytes(),&mut bytes).unwrap();
    assert!((n as usize)<=bytes.len());
    bytes.truncate(n as usize);
    String::from_utf8(bytes).unwrap()
}
fn volume_error()->&'static str {
    static TEXT:std::sync::OnceLock<String>=std::sync::OnceLock::new();
    TEXT.get_or_init(||message(0,0,"")).as_str()
}
