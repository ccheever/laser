fn parse_request(
    stream: &TcpStream,
    port: u16,
    deadline: Instant,
) -> Result<(String, String), (u16, String)> {
    let mut reader = BufReader::new(stream);
    let mut st = [0; 8];
    let mut line = [0; 8192];
    let mut req = [0; 8192];
    let mut op = k::xcli_http_next(0, 0, port.into(), &[], &mut line, &mut req, &mut st).unwrap();
    loop {
        match op {
            1 => {
                let remaining = deadline
                    .checked_duration_since(Instant::now())
                    .unwrap_or_default();
                let expired = remaining.is_zero();
                if !expired {
                    let _ = reader.get_ref().set_read_timeout(Some(remaining));
                }
                op = k::xcli_http_next(
                    op,
                    expired.into(),
                    port.into(),
                    &[],
                    &mut line,
                    &mut req,
                    &mut st,
                )
                .unwrap();
            }
            2 => {
                let (kind, bytes) = match reader.fill_buf() {
                    Ok(b) => (0, b),
                    Err(e) => (
                        match e.kind() {
                            ErrorKind::Interrupted => 1,
                            ErrorKind::TimedOut | ErrorKind::WouldBlock => 2,
                            _ => 3,
                        },
                        &[][..],
                    ),
                };
                op = k::xcli_http_next(op, kind, port.into(), bytes, &mut line, &mut req, &mut st)
                    .unwrap();
                reader.consume(st[7] as usize);
            }
            3 => {
                let m = st[4] as usize;
                let t = st[5] as usize;
                return Ok((
                    String::from_utf8(req[..m].to_vec()).unwrap(),
                    String::from_utf8(req[m + 1..t].to_vec()).unwrap(),
                ));
            }
            _ => {
                let mut msg = [0; 128];
                let r = k::xcli_http_issue(op, &mut msg).unwrap();
                assert_ne!(r, 0);
                return Err((
                    (r >> 32) as u16,
                    std::str::from_utf8(&msg[..r as u32 as usize])
                        .unwrap()
                        .to_owned(),
                ));
            }
        }
    }
}
