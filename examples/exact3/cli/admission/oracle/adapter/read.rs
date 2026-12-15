fn read_bounded_stdin<R: std::io::Read>(mut reader: R, limit: usize) -> std::io::Result<String> {
    let mut st = [0; 4];
    let mut dst = [0; 128];
    let mut data = Vec::new();
    let mut error = None;
    let (mut reply, mut count) = (0, 0);
    loop {
        match crate::bridge::library::xcli_check_read(
            &data,
            limit as u64,
            reply,
            count,
            &mut st,
            &mut dst,
        )
        .unwrap()
        {
            0 => {
                return match st[3] {
                    0 => Ok(String::from_utf8(data).unwrap()),
                    1 => Err(error.take().unwrap()),
                    2 => Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        String::from_utf8(dst[..st[2] as usize].to_vec()).unwrap(),
                    )),
                    _ => unreachable!(),
                }
            }
            1 => {
                let at = st[1] as usize;
                data.resize(at + st[2] as usize, 0);
                (reply, count) = match reader.read(&mut data[at..]) {
                    Ok(n) => (0, n as u64),
                    Err(e) => {
                        let tag = if e.kind() == std::io::ErrorKind::Interrupted {
                            1
                        } else {
                            2
                        };
                        error = Some(e);
                        (tag, 0)
                    }
                };
                data.truncate(at + count as usize);
            }
            _ => unreachable!(),
        }
    }
}
