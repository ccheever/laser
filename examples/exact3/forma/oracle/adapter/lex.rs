use laser_forma as k;

fn text(mut bytes: Vec<u8>, written: u64) -> String {
    bytes.truncate(usize::try_from(written).unwrap());
    String::from_utf8(bytes).unwrap()
}

pub(crate) fn lines(src: &str) -> (Vec<Line>, Vec<Diagnostic>) {
    let count = k::forma_lines(src.as_bytes(), &mut []).unwrap() as usize;
    let mut rows = vec![0; count * 6];
    assert_eq!(k::forma_lines(src.as_bytes(), &mut rows).unwrap() as usize, count);
    let mut out = Vec::new();
    let mut errors = Vec::new();
    for row in rows.chunks_exact(6) {
        let [tag, start, end, indent, line, col] = <[u32; 6]>::try_from(row).unwrap();
        match tag {
            0 => out.push(Line {
                indent: indent as usize,
                text: src[start as usize..end as usize].to_owned(),
                line,
                col,
            }),
            1 => {
                let mut id = vec![0; 64];
                let n = k::forma_indent_words(true, &mut id).unwrap();
                assert_eq!(text(id, n), "forma-indent");
                let mut message = vec![0; 64];
                let n = k::forma_indent_words(false, &mut message).unwrap();
                errors.push(Diagnostic::new("forma-indent", text(message, n), line, col));
            }
            other => panic!("line status {other}"),
        }
    }
    (out, errors)
}

fn strip_comment(raw: &str) -> &str {
    &raw[..k::forma_split_comment(raw.as_bytes()).unwrap() as usize]
}

pub(crate) fn split_comment(raw: &str) -> (&str, Option<&str>) {
    let body = strip_comment(raw);
    (body, raw.get(body.len()..).filter(|s| !s.is_empty()))
}

pub(crate) fn split_top(s: &str, sep: char) -> Option<(&str, &str)> {
    match k::forma_split_top(s.as_bytes(), sep as u32).unwrap() {
        0xffff_ffff_ffff_fffe => None,
        p => Some((&s[..p as u32 as usize], &s[(p >> 32) as usize..])),
    }
}

pub(crate) fn words(s: &str) -> Vec<(usize, &str)> {
    let mut rows = vec![0; s.len() + 1];
    let count = k::forma_words(s.as_bytes(), &mut rows).unwrap() as usize;
    rows[..count*2].chunks_exact(2).map(|r| {
        let start = r[0] as usize;
        (start, &s[start..r[1] as usize])
    }).collect()
}

pub(crate) fn tight_equals(s: &str) -> String {
    let mut dst = vec![0; s.len()];
    let n = k::forma_tight_equals(s.as_bytes(), &mut dst).unwrap();
    assert!(n <= dst.len() as u64);
    text(dst, n)
}

pub(crate) fn unquote(s: &str) -> Result<String, String> {
    let mut dst = vec![0; s.len().max(48)];
    let result = k::forma_unquote(s.as_bytes(), &mut dst).unwrap();
    let value = text(dst, result & 0xffff_ffff);
    match result >> 32 {
        0 => Ok(value),
        1 => Err(value),
        other => panic!("unquote status {other}"),
    }
}

pub(crate) fn rewrite_names(s: &str, mut named: impl FnMut(&str) -> Option<String>) -> String {
    let mut dst = Vec::new();
    let mut start = 0u32;
    loop {
        let previous = k::forma_previous(&dst).unwrap();
        let request = k::forma_rewrite_request(s.as_bytes(), start, previous).unwrap();
        let (a, b) = (request as u32, (request >> 32) as u32);
        let prefix = &s.as_bytes()[start as usize..a as usize];
        let word = &s[a as usize..b as usize];
        let replacement = if a == b { None } else { named(word) };
        let answer = replacement.as_deref().unwrap_or(word).as_bytes();
        let used = dst.len();
        dst.resize(used + prefix.len() + answer.len(), 0);
        let n = k::forma_rewrite_append(prefix, answer, &mut dst[used..]).unwrap();
        assert_eq!(n as usize, dst.len() - used);
        if a == b {
            return String::from_utf8(dst).unwrap();
        }
        start = b;
    }
}

pub(crate) fn is_ident(s: &str) -> bool {
    k::forma_is_ident(s.as_bytes()).unwrap()
}

/// Token name in the Forma grammar.
pub fn is_name(s: &str) -> bool {
    k::forma_is_name(s.as_bytes()).unwrap()
}
