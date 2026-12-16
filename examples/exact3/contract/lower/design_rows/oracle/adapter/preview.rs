// The Rust checker accepts an owned Design. Lend its existing source
// declarations unchanged and append only the overlay returned by K.
// The plan also selects the active expression handles after a refusal.
fn check_preview(
    design: &forma::Design,
    exprs: &[(String, bool)],
) -> Option<(forma::Folding, Vec<String>)> {
    let mut active = exprs.iter().collect::<Vec<_>>();
    let mut refused: Vec<forma::Diagnostic> = Vec::new();
    loop {
        let mut text = String::new();
        let mut strict = Vec::new();
        let mut ends = Vec::new();
        for (expr, flag) in &active {
            text.push_str(expr);
            strict.push(u8::from(*flag));
            ends.push(word(text.len()));
        }
        let mut messages = String::new();
        let mut errors = Vec::new();
        for d in &refused {
            messages.push_str(d.id);
            let mid = word(messages.len());
            messages.push_str(&d.message);
            errors.extend([d.line, d.col, mid, word(messages.len())]);
        }
        // Grammar records use 32 bytes plus the name and expression.
        // Each book adds a 20-byte link. The materialized projection
        // keeps its original header while the candidate is appended.
        let header = 20 + design.name.len();
        let raw = header + text.len() + 48 * active.len();
        let source = raw + 28 + 20 * active.len();
        let mut rows = vec![0; source + header + 20];
        let mut plan = vec![0; 5 * active.len()];
        let mut keep = vec![0; active.len()];
        let n = k::cl_rows_preview(
            1,
            design.name.as_bytes(),
            text.as_bytes(),
            &strict,
            &ends,
            messages.as_bytes(),
            &errors,
            &mut vec![0; raw],
            &mut vec![0; source],
            &mut rows,
            &mut vec![0; 24 + messages.len() + 20 * refused.len()],
            &mut vec![0; refused.len()],
            &mut vec![0; refused.len()],
            &mut keep,
            &mut plan,
        )
        .unwrap();
        assert_ne!(n, u32::MAX, "invalid preview projection");
        if n == u32::MAX - 1 {
            return None;
        }
        let mut candidate = design.clone();
        let mut names = Vec::new();
        let string = |a: u32, b: u32| {
            std::str::from_utf8(&rows[a as usize..b as usize])
                .unwrap()
                .to_owned()
        };
        for r in plan[..5 * n as usize].chunks_exact(5) {
            let at = |value| forma::At {
                value,
                line: r[0],
                col: 1,
            };
            let value = string(r[3], r[4]);
            names.push(value.clone());
            candidate.tokens.push(forma::Token {
                name: at(string(r[1], r[2])),
                kind: None,
                value: at(value),
                whens: vec![],
                meta: vec![],
            });
        }
        match forma::check_design(candidate, crate::theme::vocab_ref()) {
            Ok(folding) => return Some((folding, names)),
            Err(errors) => {
                active = keep[..n as usize]
                    .iter()
                    .map(|&i| active[i as usize])
                    .collect();
                refused = errors;
            }
        }
    }
}
