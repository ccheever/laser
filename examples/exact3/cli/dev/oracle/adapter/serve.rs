fn handle_connection(mut stream: TcpStream, port: u16, state: &RwLock<ActiveState>) {
    let deadline = Instant::now() + IO_TIMEOUT;
    let _ = stream.set_read_timeout(Some(IO_TIMEOUT));
    let _ = stream.set_write_timeout(Some(IO_TIMEOUT));
    let parsed = parse_request(&stream, port, deadline);
    serve(&mut stream, parsed, state);
}

fn serve(
    stream: &mut impl Write,
    parsed: Result<(String, String), (u16, String)>,
    state: &RwLock<ActiveState>,
) {
    let (mut code, method, raw, error) = match parsed {
        Ok((method, raw)) => (0, method, raw, None),
        Err((code, msg)) => (code, String::new(), String::new(), Some(msg)),
    };
    let mut ok = error.is_none();
    let mut st = [0; 4];
    let mut msg = [0; 64];
    let mut op = 0;
    let mut snapshot: Option<ActiveState> = None;
    let mut file = None;
    let mut loc: Option<String> = None;
    let mut kind = 0;
    loop {
        op = k::xcli_serve(
            op,
            code.into(),
            kind,
            ok,
            snapshot.as_ref().is_some_and(|s| s.error_html.is_some()),
            snapshot.as_ref().is_some_and(|s| s.dir.is_some()),
            loc.is_some(),
            method.as_bytes(),
            raw.as_bytes(),
            loc.as_deref().unwrap_or_default().as_bytes(),
            &mut st,
            &mut msg,
        )
        .unwrap();
        let mut send = |body: &[u8], location: Option<&str>| {
            send_response(stream, st[0] as u16, st[1], body, location, st[2] != 0)
        };
        match op {
            0 => return,
            1 => {
                snapshot = state.read().ok().map(|s| s.clone());
                ok = snapshot.is_some();
            }
            2 => {
                let s = snapshot.as_ref().unwrap();
                match resolve_request(s.dir.as_ref().unwrap(), &s.routes, &raw) {
                    Resolved::File {
                        status,
                        content_type,
                        body,
                    } => {
                        code = status;
                        kind = content_type;
                        file = Some(body);
                    }
                    Resolved::Redirect { status, location } => {
                        code = status;
                        loc = Some(location);
                    }
                }
            }
            3 => return send(error.as_ref().unwrap().as_bytes(), None),
            4 => return send(&msg[..st[3] as usize], None),
            5 => return send(snapshot.as_ref().unwrap().revision.as_bytes(), None),
            6 => {
                let s = snapshot.as_ref().unwrap();
                return send(
                    &inject_reload(s.error_html.as_ref().unwrap().as_bytes(), &s.revision),
                    None,
                );
            }
            7 => return send(&[], loc.as_deref()),
            8 => return send(file.as_ref().unwrap(), None),
            9 => {
                return send(
                    &inject_reload(file.as_ref().unwrap(), &snapshot.as_ref().unwrap().revision),
                    None,
                )
            }
            _ => unreachable!(),
        }
    }
}
