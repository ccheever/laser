fn wire_session() -> transport::host::Session {
    let mut session = transport::host::Session::new(1).unwrap();
    session.create(0).unwrap();
    session
}

fn diagnostic(decode: bool, code: u32, x: u32, y: u32, raw: &[u8], text: &str) -> String {
    if !decode && code != 15 && code != 26 && (raw.len() > PAGE || text.len() > PAGE) {
        // The VM already owns these UTF-8 bytes. Get punctuation from K
        // once, then splice the host loans into the returned String.
        let mut out = diagnostic(false, code, x, y, &[], "");
        if code == 24 {
            out.insert_str(1, std::str::from_utf8(raw).unwrap());
        }
        out.insert_str(out.len() - usize::from(code == 22), text);
        return out;
    }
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
) -> Result<Option<Pieces>, String> {
    if raw.len() > PAGE || arity > u32::MAX as usize {
        let p =
            Pieces::read(raw).map_err(|(code, _, x, y)| diagnostic(true, code, x, y, &[], ""))?;
        if arity != p.arity {
            let mut error = diagnostic(true, u32::MAX - 1, arity as u32, p.arity as u32, &[], "");
            if arity > u32::MAX as usize {
                error = error.replacen(&(arity as u32).to_string(), &arity.to_string(), 1);
            }
            return Err(error);
        }
        debug_assert!(p.used <= raw.len());
        return Ok(Some(p));
    }
    let size = raw.len().min(64);
    let mut header = vec![0; size];
    let mut data = vec![0; size];
    let mut text = vec![0; size];
    let arity = arity as u32;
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
                return Ok(None);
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
    let mut pos = 0;
    loop {
        let end = text.floor_char_boundary((pos + PAGE).min(text.len()));
        let op = session
            .view(
                0,
                reply,
                string,
                target as u32,
                &text.as_bytes()[pos..end],
                &mut dst[pos..end],
            )
            .unwrap();
        assert_ne!(op, 0);
        if end == text.len() {
            return (op, String::from_utf8(dst).unwrap());
        }
        pos = end;
    }
}

impl Pieces {
    fn mismatch(&self, raw: &[u8], kind: u32, i: usize) -> String {
        fn render(nodes: &[Piece], raw: &[u8], index: usize, out: &mut String) {
            let n = &nodes[index];
            let tag = n.meta[0] as u32;
            if tag < 5 {
                out.push_str(&diagnostic(false, 26, 0, 0, &raw[n.start..n.end], ""));
                return;
            }
            out.push_str(&diagnostic(false, 27, tag, 0, &[], ""));
            let mut child = index + 1;
            while child < n.next {
                if child != index + 1 {
                    out.push_str(&diagnostic(false, 28, 0, 0, &[], ""));
                }
                render(nodes, raw, child, out);
                child = nodes[child].next;
            }
            out.push_str(&diagnostic(false, 29, tag, 0, &[], ""));
        }
        let mut out = diagnostic(false, 25, kind, 0, &[], "");
        render(&self.nodes, raw, i, &mut out);
        out
    }
}
