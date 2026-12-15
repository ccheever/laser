fn problem(schema: bool) -> String {
    let mut dst = [0; 96];
    let n = k::host_problem(schema, &mut dst).unwrap();
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()
}

fn headers(values: &[(String, String)]) -> Vec<u8> {
    let mut b = vec![];
    for (k, v) in values {
        for s in [k, v] {
            b.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
            b.extend(s.as_bytes());
        }
    }
    b
}

pub fn read_reply(from: &mut impl BufRead, line: &mut Vec<u8>) -> io::Result<usize> {
    let start = line.len();
    loop {
        let mut error = None;
        let (status, chunk) = match from.fill_buf() {
            Ok(data) => (0, data),
            Err(e) => {
                let code = if e.kind() == io::ErrorKind::Interrupted {
                    1
                } else {
                    2
                };
                error = Some(e);
                (code, &[][..])
            }
        };
        let at = line.len();
        let mut result = k::host_receive(at as u64, status, chunk, &mut []).unwrap();
        if result >> 32 == 5 {
            line.resize(at + result as u32 as usize, 0);
            result = k::host_receive(at as u64, status, chunk, &mut line[at..]).unwrap();
        }
        let n = result as u32 as usize;
        match result >> 32 {
            0 | 1 => {
                from.consume(n);
                if result >> 32 == 1 {
                    return Ok(line.len() - start);
                }
            }
            2 => return Err(io::Error::new(io::ErrorKind::InvalidData, problem(false))),
            3 => continue,
            4 => return Err(error.unwrap()),
            _ => unreachable!(),
        }
    }
}
