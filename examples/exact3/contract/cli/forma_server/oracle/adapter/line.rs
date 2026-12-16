fn read_line(input: &mut impl BufRead, limit: usize) -> std::io::Result<Option<Option<Vec<u8>>>> {
    let mut state = [0; 3];
    let mut line = Vec::new();
    loop {
        let chunk = input.fill_buf()?;
        let code = crate::fs_ffi::cli_forma_serve_run(chunk, limit.try_into().unwrap(), &mut state, &mut line).unwrap();
        match code {
            4 => {
                line.resize((state[0] as usize + chunk.len()).min(limit), 0);
                continue;
            }
            0..=3 => input.consume(state[2] as usize),
            _ => panic!("invalid line loan"),
        }
        match code {
            1 => {
                line.truncate(state[0] as usize);
                return Ok(Some(Some(line)));
            }
            2 => return Ok(Some(None)),
            3 => return Ok(None),
            _ => {}
        }
    }
}
