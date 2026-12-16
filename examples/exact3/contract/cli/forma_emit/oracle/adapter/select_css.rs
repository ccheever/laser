    let mut header = css_header(app, path.is_file(), 0);
    let request = crate::fe::call(ffi::cli_fe_css_turn, &header);
    let compiled = match request.as_slice() {
        [b'O', _, 34, _, 1, 0] => Ok(contract::fe_overlay(lease, built, path, text)),
        [b'I', _, 34, _, 1, 0] => crate::forma::admission(text, &svgs, None),
        _ => unreachable!(),
    };
    header[44..48].copy_from_slice(&[request[1], request[2], request[3], request[0]]);
    let compiled = compiled.map_err(|message| {
        let mut error = header.clone();
        error.extend(crate::fe::packet(0, 0, &[&message]));
        let text = crate::fe::text(ffi::cli_fe_css_turn, &error);
        text.strip_prefix('E').unwrap().to_owned()
    })?;
