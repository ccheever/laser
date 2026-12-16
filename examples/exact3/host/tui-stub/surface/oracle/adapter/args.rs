fn wire_session() -> transport::host::Session {
    let mut session = transport::host::Session::new(1).unwrap();
    session.create(0).unwrap();
    session
}

fn diagnostic(decode: bool, code: u32, x: u32, y: u32, raw: &[u8], text: &str) -> String {
    let mut dst = vec![0; 128];
    loop {
        let n = messages::ffi::tui_wire_message(decode, code, x, y, raw, text.as_bytes(), &mut dst)
            .unwrap() as usize;
        assert_ne!(n, 0);
        if n <= dst.len() {
            dst.truncate(n);
            return String::from_utf8(dst).unwrap();
        }
        dst.resize(n, 0);
    }
}

fn read_arguments(
    session: &mut transport::host::Session,
    raw: &[u8],
    arity: usize,
) -> Result<(), String> {
    let size = raw.len().min(64);
    let mut header = vec![0; size];
    let mut data = vec![0; size];
    let mut text = vec![0; size];
    let arity = arity.try_into().unwrap();
    for _ in 0..2 {
        let mut progress = [0; 4];
        let status =
            ffi::tui_args(raw, arity, &mut progress, &mut header, &mut data, &mut text).unwrap();
        let [_, x, y, n] = progress;
        match status {
            0 => {
                assert!(
                    session
                        .load(
                            0,
                            &header[..x as usize],
                            &data[..x as usize],
                            &text[..y as usize]
                        )
                        .unwrap()
                );
                return Ok(());
            }
            0xfffffffd => {
                header.resize(x as usize, 0);
                data.resize(x as usize, 0);
                text.resize(y as usize, 0);
            }
            0xfffffffe => return Err(diagnostic(true, status, arity, n as u32, &[], "")),
            1 | 10 | 11 | 16 | 17 | 18 => {
                return Err(diagnostic(true, status, x as u32, y as u32, &[], ""));
            }
            _ => return Err("argument storage exhausted".into()),
        }
    }
    Err("argument storage exhausted".into())
}

fn property(
    session: &mut transport::host::Session,
    reply: bool,
    string: bool,
    target: usize,
    text: &str,
) -> (u32, String) {
    let mut dst = vec![0; text.len()];
    let op = session
        .view(
            0,
            reply,
            string,
            target.try_into().unwrap(),
            text.as_bytes(),
            &mut dst,
        )
        .unwrap();
    (op, String::from_utf8(dst).unwrap())
}
