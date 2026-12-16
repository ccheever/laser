#[derive(Debug, PartialEq)]
pub(super) struct Lit {
    pub text: String,
    pub joined: bool,
    pub grant: bool,
}

pub(super) fn literals(text: &str, typescript: bool) -> Option<Vec<Lit>> {
    let n = text.len();
    // The opener and terminator consume at least two bytes per row.
    let mut rows = vec![0; n.saturating_mul(2).min(u32::MAX as usize)];
    let len = cli_k::cli_literals(
        text.as_bytes(),
        typescript,
        &mut vec![0; n],
        &mut vec![0; n.saturating_add(1).min(u32::MAX as usize)],
        &mut vec![0; n],
        &mut vec![0; n],
        &mut vec![0; n],
        &mut rows,
    )
    .unwrap();
    if len == -2 {
        return None;
    }
    let records = rows[..usize::try_from(len).unwrap()].chunks_exact(4);
    assert!(records.remainder().is_empty());
    Some(
        records
            .map(|r| Lit {
                text: text[r[0] as usize..r[1] as usize].into(),
                joined: r[2] != 0,
                grant: r[3] != 0,
            })
            .collect(),
    )
}

pub(super) fn decode_grant(text: &str, typescript: bool) -> Option<String> {
    let mut dst = vec![0; text.len()];
    let len = cli_k::cli_decode_grant(text.as_bytes(), typescript, &mut dst).unwrap();
    if len == -2 {
        return None;
    }
    dst.truncate(usize::try_from(len).unwrap());
    Some(String::from_utf8(dst).unwrap())
}

pub(super) fn keys(lits: &[Lit], line: &str) -> Option<Vec<String>> {
    let mut source = String::new();
    let mut rows = Vec::new();
    for lit in lits {
        let start = u32::try_from(source.len()).unwrap();
        source.push_str(&lit.text);
        rows.extend([
            start,
            u32::try_from(source.len()).unwrap(),
            lit.joined as u32,
            lit.grant as u32,
        ]);
    }
    let mut dst = vec![0; source.len().saturating_mul(2).min(u32::MAX as usize)];
    let len = cli_k::cli_grant_keys(source.as_bytes(), &rows, line.as_bytes(), &mut dst).unwrap();
    if len == -2 {
        return None;
    }
    let ranges = dst[..usize::try_from(len).unwrap()].chunks_exact(2);
    assert!(ranges.remainder().is_empty());
    Some(
        ranges
            .map(|r| source[r[0] as usize..r[1] as usize].to_owned())
            .collect(),
    )
}
