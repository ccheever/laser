fn ibx_text(key: u32) -> String {
    let mut dst = [0; 96];
    let n = crate::k::ibx_turn_text(key, &mut dst).unwrap();
    std::str::from_utf8(&dst[..n as usize]).unwrap().to_owned()
}
