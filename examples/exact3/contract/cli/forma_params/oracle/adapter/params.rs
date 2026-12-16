fn buffer(mut fill: impl FnMut(&mut [u8]) -> i64) -> Option<String> {
    let mut buf = vec![0; 256];
    loop {
        let n = fill(&mut buf);
        if n == -4 {
            return None;
        }
        if n != -1 {
            buf.truncate(usize::try_from(n).unwrap());
            return Some(String::from_utf8(buf).unwrap());
        }
        assert!(buf.len() < u32::MAX as usize);
        buf.resize((buf.len().saturating_mul(2)).min(u32::MAX as usize), 0);
    }
}

fn failed_load(read: u32, rooted: bool) -> AppParams {
    match cli_k::cli_params_of(read, rooted, false).unwrap() {
        1 => AppParams::default(),
        2 => AppParams {
            failed: true,
            ..AppParams::default()
        },
        _ => unreachable!(),
    }
}

fn fp_diagnostic(
    d: &exact_forma::Diagnostic,
    app: &AppParams,
    design: Option<&Path>,
) -> (u32, u32, String, Option<String>) {
    let b = crate::fp::diagnostics(app);
    let data = crate::fp::pairs(app);
    let mut slots = vec![0; 10 * app.tokens.len()];
    let mut lengths = vec![0; app.tokens.len()];
    let mut pos = [0; 4];
    let path = design.map(Path::to_string_lossy).unwrap_or_default();
    let mut shown = Vec::new();
    let mut clean = Vec::new();
    let mut file = Vec::new();
    let result = buffer(|dst| {
        shown.resize(dst.len(), 0);
        clean.resize(dst.len(), 0);
        file.resize(dst.len(), 0);
        cli_k::cli_fp_diagnose(
            &b.0,
            d.message.as_bytes(),
            &data,
            path.as_bytes(),
            d.id.as_bytes(),
            d.line,
            d.col,
            design.is_some(),
            &mut slots,
            &mut lengths,
            &mut pos,
            &mut shown,
            &mut clean,
            &mut file,
            dst,
        )
        .unwrap()
    })
    .unwrap();
    clean.truncate(pos[2] as usize);
    let location = (pos[3] != u32::MAX).then(|| {
        file.truncate(pos[3] as usize);
        String::from_utf8(file).unwrap()
    });
    (
        pos[0],
        pos[1],
        if design.is_some() {
            result
        } else {
            String::from_utf8(clean).unwrap()
        },
        location,
    )
}
fn fp_relocate(d: &mut exact_forma::Diagnostic, app: &AppParams) -> Option<String> {
    let (line, col, message, path) = fp_diagnostic(d, app, None);
    d.line = line;
    d.col = col;
    d.message = message;
    path
}
fn fp_located(d: &exact_forma::Diagnostic, app: &AppParams, design: &Path) -> String {
    fp_diagnostic(d, app, Some(design)).2
}
