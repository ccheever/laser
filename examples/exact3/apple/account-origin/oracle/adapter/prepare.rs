        let mut auth = None;
        let mut bytes = None;
        let mut backend = None;
        let mut error: Option<String> = None;
        let mut op = 0;
        let mut suffix = [0; 64];
        loop {
            let result = crate::k::ao_prepare(op,error.is_none(),&mut suffix).unwrap();
            op = result as u32;
            match op {
                0 => {
                    let mut reason=error.unwrap();
                    reason.push_str(std::str::from_utf8(&suffix[..(result>>32) as usize]).unwrap());
                    return Err(reason);
                }
                1 => match read_record(&read) {
                    Ok((value,_)) => auth = Some(value),
                    Err(e) => error = Some(e),
                },
                2 => match std::fs::read(&envelope) {
                    Ok(value) => bytes = Some(value),
                    Err(e) => error = Some(e.to_string()),
                },
                3 => match KeychainBackend::for_app(Security,&app_id,SERVICE) {
                    Ok(value) => backend = Some(value),
                    Err(e) => error = Some(e.to_string()),
                },
                4 => return Ok(Prepared {
                    envelope: bytes.unwrap(),
                    backend: backend.unwrap(),
                    auth: auth.unwrap(),
                }),
                _ => unreachable!(),
            }
        }
