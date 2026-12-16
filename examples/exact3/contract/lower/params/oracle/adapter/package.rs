// Rust owns parsed token payloads and the optional component metadata.
// K supplies the admitted rows and every resulting line coordinate.
pub(crate) fn merged_design(
    own: Option<forma::Design>,
    packages: &[DesignSource],
) -> Option<forma::Design> {
    if packages.is_empty() {
        return own;
    }
    let mut merged = own.unwrap_or_default();
    let mut app = cl_ffi::FormaInput::default();
    app.row(1, 1, 1, &merged.name, "", 0);
    for (kind, rows) in [(4, &merged.tokens), (5, &merged.icons)] {
        for t in rows {
            app.row(
                kind,
                t.name.line,
                t.name.col,
                &t.name.value,
                &t.value.value,
                t.value.col,
            );
        }
    }
    for (band, source) in packages.iter().enumerate() {
        let Ok(d) = forma::parse(&source.text) else {
            continue;
        };
        let mut input = cl_ffi::FormaInput::default();
        input.row(1, 1, 1, &d.name, "", 0);
        for a in &d.axes {
            input.row(2, a.name.line, a.name.col, &a.name.value, "", 0);
        }
        for a in &d.dials {
            input.row(
                3,
                a.name.line,
                a.name.col,
                &a.name.value,
                &a.value.value,
                a.value.col,
            );
        }
        for a in &d.params {
            input.row(
                6,
                a.name.line,
                a.name.col,
                &a.name.value,
                &a.value.value,
                a.value.col,
            );
        }
        for e in d.exports.iter().flatten() {
            input.row(7, e.line, e.col, &e.value, "", 0);
        }
        let mut coords = Vec::new();
        let mut ends = Vec::new();
        for (kind, rows) in [(4, &d.tokens), (5, &d.icons)] {
            for t in rows {
                let p = input.0.len();
                input.row(
                    kind,
                    t.name.line,
                    t.name.col,
                    &t.name.value,
                    &t.value.value,
                    t.value.col,
                );
                input
                    .0
                    .extend(u32::try_from(ends.len()).unwrap().to_le_bytes());
                let size = u32::try_from(input.0.len() - p).unwrap();
                input.0[p..p + 4].copy_from_slice(&size.to_le_bytes());
                coords.extend([t.name.line, t.value.line]);
                for w in &t.whens {
                    coords.extend([w.line, w.value.line]);
                }
                ends.push(u32::try_from(coords.len()).unwrap());
            }
        }
        let mut data = vec![0; 3 * (app.0.len() + input.0.len()) + source.home.len() + 32];
        let mut rows = vec![0; 2 * data.len()];
        let status = cl_ffi::cl_var_tokens_package(
            &app.0,
            &input.0,
            source.package.as_deref().unwrap_or("").as_bytes(),
            source.home.as_bytes(),
            band.try_into().unwrap(),
            source.text.lines().count().try_into().unwrap(),
            &ends,
            &mut coords,
            &mut data,
            &mut rows,
        )
        .unwrap();
        if status == 2 {
            continue;
        }
        assert_eq!(status, 1);
        let mut lines = coords.into_iter();
        for (group, dest) in [(d.tokens, &mut merged.tokens), (d.icons, &mut merged.icons)] {
            for mut t in group {
                t.name.line = lines.next().unwrap();
                t.value.line = lines.next().unwrap();
                for w in &mut t.whens {
                    w.line = lines.next().unwrap();
                    w.value.line = lines.next().unwrap();
                }
                if t.name.line != u32::MAX {
                    dest.push(t)
                }
            }
        }
        assert!(lines.next().is_none());
    }
    Some(merged)
}
