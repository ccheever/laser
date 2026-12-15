mod k {
    include!(concat!(env!("S"), "/abi/rigid.rs"));
}
fn main() {
    let mut text = [0u8; 19];
    assert_eq!(k::rg_digest_line(&mut text[..18]).unwrap(), 0);
    let size = k::rg_digest_line(&mut text).unwrap();
    print!("{}", std::str::from_utf8(&text[..size as usize]).unwrap());
}
