use game_k::shape::game_space_readout;
fn line(name:&str,ms:f64,header:bool)->String{
    let n=game_space_readout(name.as_bytes(),ms,header,&mut []).unwrap();
    assert_ne!(n,u32::MAX);
    let mut dst=vec![0;n as usize];
    assert_eq!(game_space_readout(name.as_bytes(),ms,header,&mut dst).unwrap(),n);
    String::from_utf8(dst).unwrap()
}
pub fn header()->&'static str{
    static HEADER:std::sync::OnceLock<String>=std::sync::OnceLock::new();
    HEADER.get_or_init(||line("",0.,true))
}
pub fn beside(cell:&str,ms:f64)->String{line(cell,ms,false)}
