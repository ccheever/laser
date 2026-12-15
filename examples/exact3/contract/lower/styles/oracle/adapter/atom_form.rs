fn atom_form_decision(
    name: &str,
    key: &str,
    text: &[u8],
    literal: bool,
    prior: u32,
    phase: u32,
    span: Span,
) -> Result<(u32, String), LowerError> {
    let mut dst = vec![0; name.len() + key.len() + text.len() + 256];
    let result = cl_ffi::cl_styles_atom_form(
        name.as_bytes(),
        key.as_bytes(),
        text,
        literal,
        prior,
        phase,
        &mut dst,
    )
    .unwrap();
    crate::tags::record("atom_form");
    let op = (result >> 32) as u32;
    let data = std::str::from_utf8(&dst[..result as u32 as usize]).unwrap();
    if op != 8 {
        return Ok((op, data.to_owned()));
    }
    let (id, message) = data.split_once('\0').unwrap();
    let id = match id {
        "lower-atom-style" => "lower-atom-style",
        "lower-atom-duplicate" => "lower-atom-duplicate",
        _ => panic!("invalid atom diagnostic"),
    };
    err(id, message, span)
}

pub(super) fn declare_atoms(&mut self, file: &File) -> Result<(), LowerError> {
    for declaration in &file.atoms {
        let name = &declaration.name;
        let mut form = String::new();
        let mut role = String::new();
        let mut style = style::AtomStyle::default();
        let mut prior = 0;
        for attr in &declaration.attrs {
            let text = match &attr.value {
                Expr::Str(text, _) => Some(text.as_bytes()),
                _ => None,
            };
            let (op, value) = Self::atom_form_decision(
                name,
                &attr.name,
                text.unwrap_or_default(),
                text.is_some(),
                prior,
                0,
                attr.span,
            )?;
            match op {
                1 | 2 => {
                    prior = op;
                    form = value;
                }
                3 => role = value,
                4 => self.atom_style_row(name, attr, &mut style)?,
                _ => panic!("invalid atom attribute request"),
            }
        }
        let finish = |phase, keys: &[u8]| {
            Self::atom_form_decision(name, "", keys, false, prior, phase, declaration.span)
                .map(|pair| pair.0)
        };
        assert_eq!(finish(1, &[])?, 5);
        let packed = style.finish(name, prior, &form, &role)?;
        let phase = self.atoms.insert(&packed);
        assert_eq!(finish(phase, &[])?, 7);
    }
    Ok(())
}
