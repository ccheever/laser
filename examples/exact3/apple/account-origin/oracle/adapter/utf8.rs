pub fn view_text(bytes: &[u8]) -> Result<&str, String> {
    let mut message = [0; 96];
    let n = crate::k::ao_view_text(bytes, &mut message).unwrap();
    if n != 0 {
        return Err(String::from_utf8(message[..n as usize].to_vec()).unwrap());
    }
    Ok(std::str::from_utf8(bytes).expect("validated by K"))
}
