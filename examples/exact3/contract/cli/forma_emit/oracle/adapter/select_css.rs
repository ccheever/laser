    let mut header = css_header(app, path.is_file(), 0);
    let request = crate::fe::call(ffi::cli_fe_css_turn, &header);
    let compiled = match request[0] {
        b'O' => crate::forma::admission_with_overlay(
            text,
            &svgs,
            Some((built.to_path_buf(), path.to_path_buf())),
        ),
        b'I' => crate::forma::admission(text, &svgs, None),
        _ => unreachable!(),
    };
    header[44..48].copy_from_slice(&u32::from(request[1]).to_le_bytes());
    let compiled = compiled.map_err(|message| {
        let mut error = header.clone();
        error.extend(crate::fe::packet(0, 0, &[&message]));
        let text = crate::fe::text(ffi::cli_fe_css_turn, &error);
        text.strip_prefix('E').unwrap().to_owned()
    })?;
