    let count = u32::try_from(parts.len()).unwrap();
    let hex = parts.get(2).map_or("",String::as_str);
    let mut bytes = vec![0; hex.len()/2];
    let mut error = [0; 256];
    let mut size = [0];
    let n = crate::k_ts::cli_command_ts_build(count, hex.as_bytes(), &mut bytes,
                                             &mut error, &mut size).unwrap();
    if n == -2 {
        return Err(io_error(String::from_utf8(error[..size[0] as usize].to_vec()).unwrap()));
    }
    assert!(n >= 0);
    let mut parts = parts.into_iter();
    let bundle = parts.next().unwrap();
    let manifest = parts.next().unwrap();
    let bytecode = (n > 0).then_some(bytes);
