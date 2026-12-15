fn parse_style_length() {
    match crate::k::ibx_style(s.as_bytes()).unwrap() {
        1 => Ok(StyleLength::Full),
        2 => Ok(StyleLength::Long),
        3 => Ok(StyleLength::Medium),
        4 => Ok(StyleLength::Short),
        _ => Err(vm.make_range_error(&format!("unsupported Intl style: {s}"))),
    }
}
fn read_opt_bool() {
    if !opts.is_object() {
        return Ok(None);
    }
    let atom = vm.roots.atoms.intern(key);
    let val = get_prop_result(vm, opts, atom, None)?;
    if val.is_undefined() {
        return Ok(None);
    }
    let (tag, payload) = if let Some(b) = val.as_bool() {
        (3, b as u64)
    } else if val.is_null() {
        (1, 0)
    } else if let Some(n) = val.as_f64() {
        (2, n.to_bits())
    } else if let Some(s) = read_str(vm, val) {
        (3, s.len() as u64)
    } else {
        (4, 0)
    };
    Ok(Some(crate::k::ibx_truth(tag, payload).unwrap()))
}
fn read_locale_arg() {
    let mut current = args.first().copied();
    let mut retry = false;
    loop {
        let direct = current.is_some_and(|v| v.is_string());
        let object = current
            .filter(|v| !direct && v.is_object())
            .and_then(|v| v.as_ptr());
        let first = !retry && object.is_some_and(|p| array_len(vm, p) != 0);
        match crate::k::ibx_locale(direct, object.is_some(), first, retry).unwrap() {
            1 => return read_str(vm, current.unwrap()).unwrap_or_else(|| "en-US".into()),
            2 => {
                current = Some(array_get(vm, object.unwrap(), 0));
                retry = true;
            }
            3 => return "en-US".into(),
            _ => unreachable!(),
        }
    }
}
