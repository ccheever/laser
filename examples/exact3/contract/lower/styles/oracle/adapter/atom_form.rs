fn atom_refusal(bytes: &[u8], span: Span) -> Result<(), LowerError> {
    let (id, message) = std::str::from_utf8(bytes).unwrap().split_once('\0').unwrap();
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
        let mut fields = Vec::new();
        for attr in &declaration.attrs {
            let key = attr.name.as_bytes();
            fields.extend(u32::try_from(key.len()).unwrap().to_le_bytes());
            fields.extend(key);
            let text = match &attr.value {
                Expr::Str(text, _) => Some(text.as_bytes()),
                _ => None,
            };
            fields.push(u8::from(text.is_some()));
            let text = text.unwrap_or_default();
            fields.extend(u32::try_from(text.len()).unwrap().to_le_bytes());
            fields.extend(text);
        }
        let mut dst = vec![0; name.len() + fields.len() + 256];
        let mut state = [0; 6];
        let mut style = style::AtomStyle::default();
        loop {
            let result = cl_ffi::cl_styles_atom_declare(
                name.as_bytes(), &fields, &mut state, &mut dst,
            ).unwrap();
            crate::tags::record("atom_declare");
            let index = result as u32 as usize;
            match result >> 32 {
                4 => self.atom_style_row(name, &declaration.attrs[index], &mut style)?,
                5 => break,
                8 => {
                    let span = declaration.attrs.get(state[1] as usize)
                        .map_or(declaration.span, |attr| attr.span);
                    let begin = state[3] as usize;
                    return Self::atom_refusal(&dst[begin..begin + index], span);
                }
                _ => panic!("invalid atom declaration cursor"),
            }
        }
        let form = std::str::from_utf8(&dst[..state[3] as usize]).unwrap();
        let start = state[4] as usize;
        let role = std::str::from_utf8(&fields[start..start + state[5] as usize]).unwrap();
        let packed = style.finish(name, state[2], form, role)?;
        let phase = self.atoms.insert(&packed);
        let done = cl_ffi::cl_styles_atom_form(
            name.as_bytes(), b"", b"", false, state[2], phase, &mut dst,
        ).unwrap();
        crate::tags::record("atom_form");
        if done >> 32 == 8 {
            return Self::atom_refusal(&dst[..done as u32 as usize], declaration.span);
        }
        assert_eq!(done >> 32, 7);
    }
    Ok(())
}
