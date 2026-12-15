fn read_response() {
    let mut body = Vec::new();
    let mut chunk = [0; 8192];
    let mut state = [0; 4];
    let mut error = None;
    let mut denied = None;
    let mut answer = 0;
    let mut n = 0;
    let mut tail = &mut [][..];
    loop {
        let req =
            crate::k::ibx_receive(&mut state, headroom as u64, answer, &chunk[..n], tail).unwrap();
        tail = &mut [];
        answer = match req {
            1 => match reader.read(&mut chunk) {
                Ok(count) => {
                    n = count;
                    0
                }
                Err(e) => {
                    n = 0;
                    let code = if e.kind() == std::io::ErrorKind::Interrupted {
                        1
                    } else {
                        2
                    };
                    error = Some(e);
                    code
                }
            },
            2 => {
                denied = session.debit_response_bytes(lease, state[2]).err();
                denied.is_some() as u32
            }
            3 => {
                let add = state[2] as usize;
                let start = body.len();
                if body.try_reserve_exact(add).is_err() {
                    1
                } else {
                    body.resize(start + add, 0);
                    tail = &mut body[start..];
                    0
                }
            }
            4 => return Ok(body),
            5 => return Err(CarrierError::Denied(denied.unwrap())),
            6 => {
                return Err(CarrierError::HeapBudgetExceeded(
                    "response exceeds VM heap headroom".into(),
                ));
            }
            7 => return Err(CarrierError::Transport(error.unwrap().to_string())),
            8 => {
                return Err(CarrierError::HeapBudgetExceeded(
                    "response allocation failed".into(),
                ));
            }
            _ => unreachable!(),
        };
    }
}
