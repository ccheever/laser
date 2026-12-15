pub fn view_text(bytes: &[u8]) -> Result<&str, String> {
    let mut message = [0; 96];
    let mut at = 0;
    loop {
        let rest = &bytes[at..];
        let chunk = if rest.len() > 1 << 20 {
            let page = &rest[..1 << 20];
            &page[..crate::k::ao_text_end(page).unwrap() as usize]
        } else {
            rest
        };
        let n = crate::k::ao_view_text(chunk, at as u64, &mut message).unwrap();
        if n != 0 {
            return Err(String::from_utf8(message[..n as usize].to_vec()).unwrap());
        }
        at += chunk.len();
        if at == bytes.len() {
            break;
        }
    }
    Ok(std::str::from_utf8(bytes).expect("validated by K"))
}
