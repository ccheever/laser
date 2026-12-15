pub(crate) fn atom_style_row(
    &self,
    name: &str,
    attr: &Attr,
    style: &mut AtomStyle,
) -> Result<(), LowerError> {
    let literal = if let Expr::Str(text, _) = &attr.value {
        Some(text.as_str())
    } else {
        None
    };
    let value = literal.unwrap_or_default();
    let mut plan = [0; 10];
    let mut output = vec![0; name.len() + attr.name.len() + value.len() + 640];
    let result = cl_ffi::cl_styles_atom_style(
        name.as_bytes(),
        attr.name.as_bytes(),
        value.as_bytes(),
        literal.is_some(),
        &mut plan,
        &mut output,
    )
    .unwrap();
    crate::tags::record("atom_style");
    assert_ne!(result, u64::MAX);
    let op = result >> 32;
    let text = std::str::from_utf8(&output[..result as u32 as usize]).unwrap();
    if op == 3 {
        style.apply(&plan, "", attr.span, 3);
        let (id, detail) = text.split_once('\0').unwrap();
        assert_eq!(id, "lower-atom-style");
        return err("lower-atom-style", detail, attr.span);
    }
    let first = plan[2] as usize;
    let ids = &StyleId::ALL[first..first + plan[3] as usize];
    if op == 2 {
        let probe = Attr {
            name: attr.name[plan[1] as usize..].to_string(),
            value: Expr::Str(text.to_string(), attr.span),
            ..attr.clone()
        };
        if let Err(error) = self.check_style(&probe, ids, &Ty::String, &[], &Scope::default()) {
            style.apply(&plan, text, attr.span, 2);
            return Err(error);
        }
    } else {
        assert_eq!(op, 1);
    }
    style.apply(&plan, text, attr.span, 1);
    Ok(())
}
