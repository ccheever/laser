pub fn commands(bytes: &[u8]) -> Result<Vec<String>, String> {
    let mut buf = vec![0; 256];
    loop {
        let n = crate::ffi::at_recorded_canvas_commands(bytes, &mut buf).expect("K commands");
        if n < 0 {
            buf.resize((-n).try_into().unwrap(), 0);
            continue;
        }
        buf.truncate(n as usize);
        match buf.first() {
            Some(b'!') => return Err(String::from_utf8(buf[1..].to_vec()).unwrap()),
            Some(b'+') => {
                let text = std::str::from_utf8(&buf[1..]).unwrap();
                return Ok(text.split_terminator('\0').map(String::from).collect());
            }
            _ => panic!("K command stream has no status"),
        }
    }
}
