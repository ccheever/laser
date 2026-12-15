pub(crate) fn fold(
    design: &forma::Design,
    synthetic: &mut Vec<scan::Synthetic>,
    refuse: &mut dyn FnMut(&forma::Diagnostic, &[scan::Synthetic]),
) -> Option<forma::Folding> {
    loop {
        let mut checked = design.clone();
        for (i, s) in synthetic.iter().enumerate() {
            let mut text = [0; 16];
            let code = crate::ffi::cl_theme_synthetic(i.try_into().unwrap(), &mut text).unwrap();
            assert_ne!(code, u64::MAX);
            let at = |value: String| forma::At {
                value,
                line: (code >> 32) as u32,
                col: 1,
            };
            checked.tokens.push(forma::Token {
                name: at(String::from_utf8(text[..code as u32 as usize].to_vec()).unwrap()),
                kind: None,
                value: at(s.expr.clone()),
                whens: Vec::new(),
                meta: Vec::new(),
            });
        }
        let all = match forma::check_design(checked, vocab_ref()) {
            Ok(f) => return Some(f),
            Err(all) => all,
        };
        let strict: Vec<_> = synthetic.iter().map(|s| u8::from(s.strict)).collect();
        let lines: Vec<_> = all.iter().map(|d| d.line).collect();
        let mut said = vec![0; all.len()];
        let mut kept = vec![0; strict.len()];
        let counts = crate::ffi::cl_theme_fold(&strict, &lines, &mut said, &mut kept).unwrap();
        assert_ne!(counts, u64::MAX);
        for &i in &said[..(counts >> 32) as usize] {
            refuse(&all[i as usize], synthetic);
        }
        if counts as u32 == u32::MAX {
            return None;
        }
        *synthetic = kept[..counts as u32 as usize]
            .iter()
            .map(|&i| synthetic[i as usize].clone())
            .collect();
    }
}

fn admitted(
    sink: &mut dyn Sink,
    name: &str,
    role: Option<&(u8, String)>,
    value: &forma::Folded,
    (line, col): (u32, u32),
    origin: &Origin,
) -> bool {
    let span = sink.span(origin, line, col);
    let host = match value {
        forma::Folded::Host(forma::Host::Role(s)) => s.as_str(),
        _ => "",
    };
    let mut out = vec![0; name.len() + host.len() + 128];
    let answer = crate::ffi::cl_theme_admitted(
        name.as_bytes(),
        host.as_bytes(),
        role.map_or(u32::MAX, |r| u32::from(r.0)),
        &mut out,
    )
    .unwrap();
    if answer == 0 {
        return true;
    }
    let id = match answer >> 32 {
        1 => "lower-theme-name",
        2 => "lower-theme-tint",
        _ => panic!("malformed admission"),
    };
    out.truncate(answer as u32 as usize);
    sink.push(LowerError {
        id,
        message: String::from_utf8(out).unwrap(),
        span,
    });
    false
}
