fn style_id_by_key(name: &str) -> Option<StyleId> {
    let wire = k::xcli_admit_lookup(name.as_bytes(), true).unwrap();
    StyleId::from_bit(wire)
}

fn prop_id_by_key(name: &str) -> Option<u16> {
    u16::try_from(k::xcli_admit_lookup(name.as_bytes(), false).unwrap()).ok()
}

pub(super) fn rel_display(cwd: &Path, file: &str) -> String {
    use std::os::unix::ffi::OsStrExt;
    let mut path = std::path::PathBuf::new();
    let mut base = cwd.to_owned();
    let mut phase = 0;
    let mut dst = vec![0; file.len()];
    loop {
        let result = k::xcli_admit_display(
            file.as_bytes(),
            path.as_os_str().as_bytes(),
            base.as_os_str().as_bytes(),
            phase,
            &mut dst,
        )
        .unwrap();
        match result {
            -3 => {
                phase = match Path::new(file).canonicalize() {
                    Ok(p) => {
                        path = p;
                        1
                    }
                    Err(_) => 3,
                }
            }
            -4 => {
                phase = match cwd.canonicalize() {
                    Ok(b) => {
                        base = b;
                        2
                    }
                    Err(_) => 3,
                }
            }
            -1 => dst.resize(3 * path.as_os_str().len() + file.len() + 16, 0),
            n => {
                dst.truncate(usize::try_from(n).unwrap());
                return String::from_utf8(dst).unwrap();
            }
        }
    }
}

fn span_to_range(
    cwd: &Path,
    sources: &BTreeMap<&Path, &str>,
    file: &Path,
    span: contract_syntax::Span,
) -> Option<(String, Range)> {
    let source = sources.get(file)?;
    let mut bytes = [0; 16];
    let n = k::xcli_admit_span(
        source.as_bytes(),
        span.line,
        span.col,
        span.end_col,
        &mut bytes,
    )
    .unwrap();
    if n == 0 {
        return None;
    }
    assert_eq!(n, 16);
    let mut r = Reader(&bytes);
    let label = rel_display(cwd, &file.to_string_lossy());
    let range = Range {
        file: label.clone(),
        start: r.num(),
        end: r.num(),
        line: r.num(),
        column: r.num(),
    };
    Some((label, range))
}
