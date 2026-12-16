#[derive(Clone)]
struct Spelling {
    data: Vec<u8>,
    slots: Vec<u32>,
    lengths: Vec<u32>,
}

impl Spelling {
    fn new(app: &AppParams) -> Self {
        let data = crate::fp::pairs(app);
        let mut slots = vec![0; app.tokens.len() * 10];
        let mut lengths = vec![0; app.tokens.len()];
        let n = cli_k::cli_fp_index(&data, &mut slots, &mut lengths).unwrap();
        assert_ne!(n, u32::MAX);
        lengths.truncate(n as usize);
        Self {
            data,
            slots,
            lengths,
        }
    }
}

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
        buf.resize((buf.len() * 2).min(u32::MAX as usize), 0);
    }
}

fn failed_load(
    read: u32,
    rooted: bool,
    roots: impl FnOnce() -> Vec<std::path::PathBuf>,
) -> AppParams {
    match cli_k::cli_params_of(read, rooted, false).unwrap() {
        1 => AppParams::default(),
        2 => AppParams {
            failed: true,
            ..AppParams::default()
        },
        3 => AppParams {
            failed: true,
            package_roots: roots(),
            ..AppParams::default()
        },
        _ => unreachable!(),
    }
}

fn fp_relocate(d: &mut exact_forma::Diagnostic, app: &AppParams) -> Option<String> {
    let shown = app.shown(&d.message);
    let mut unbanded = vec![0; shown.len()];
    let n = cli_k::cli_fp_unband(shown.as_bytes(), &mut unbanded).unwrap();
    unbanded.truncate(n.try_into().unwrap());
    d.message = String::from_utf8(unbanded).unwrap();
    let b = crate::fp::diagnostics(app);
    let mut pos = [0; 2];
    let result = buffer(|dst| cli_k::cli_relocate(&b.0, d.line, d.col, &mut pos, dst).unwrap());
    [d.line, d.col] = pos;
    result
}

fn fp_located(d: &exact_forma::Diagnostic, app: &AppParams, design: &Path) -> String {
    let mut d = d.clone();
    let file = relocate(&mut d, app).unwrap_or_else(|| design.to_string_lossy().into_owned());
    buffer(|dst| {
        cli_k::cli_located(
            file.as_bytes(),
            d.line,
            d.col,
            d.id.as_bytes(),
            d.message.as_bytes(),
            dst,
        )
        .unwrap()
    })
    .unwrap()
}
