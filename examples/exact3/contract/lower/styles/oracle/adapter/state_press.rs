fn press_value(expr: &Expr) -> Vec<u8> {
    match expr {
        Expr::Number(n, _) => {
            let mut out = vec![1];
            out.extend(n.to_le_bytes());
            out
        }
        Expr::None(_) => vec![2],
        Expr::Str(text, _) => {
            let mut out = vec![3];
            out.extend(text.as_bytes());
            out
        }
        _ => vec![0],
    }
}

fn press_base(attrs: &[Attr]) -> Vec<u8> {
    let mut out = vec![];
    for attr in attrs {
        let value = press_value(&attr.value);
        for bytes in [attr.name.as_bytes(), &value] {
            out.extend(u32::try_from(bytes.len()).unwrap().to_le_bytes());
            out.extend(bytes);
        }
    }
    out
}

fn press_row(row: &Attr, base: &[Attr]) -> Result<Attr, LowerError> {
    let mut quotient = [0];
    let mut buffer = [0; 320];
    let op = cl_ffi::cl_styles_state_press(
        row.name.as_bytes(),
        &press_value(&row.value),
        &press_base(base),
        &mut quotient,
        &mut buffer,
    )
    .unwrap();
    crate::tags::record("state_press");
    match op {
        1 => Ok(row.clone()),
        2 => Ok(Attr {
            value: Expr::Number(f64::from_bits(quotient[0]), row.value.span()),
            ..row.clone()
        }),
        _ => {
            assert_eq!(op >> 32, 3);
            let (id, message) = std::str::from_utf8(&buffer[..op as u32 as usize])
                .unwrap()
                .split_once('\0')
                .unwrap();
            assert_eq!(id, "lower-attr-value");
            err("lower-attr-value", message, row.span)
        }
    }
}
