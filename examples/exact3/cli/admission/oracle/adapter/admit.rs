use crate::{bridge::library as k, parse::Reader};

fn advice(
    host: &str,
    key: &str,
    count: usize,
    ranged: bool,
    explicit: bool,
    guidance: impl FnOnce(&str) -> Option<String>,
) -> (Option<String>, String) {
    let hint = k::xcli_admit_guidance(key.as_bytes(), ranged, explicit)
        .unwrap()
        .then(|| guidance(key))
        .flatten();
    let text = hint.as_deref().unwrap_or_default();
    let mut buf = vec![0; 1280 + key.len() + host.len() + 2 * text.len()];
    let n = k::xcli_admit(
        host.as_bytes(),
        key.as_bytes(),
        text.as_bytes(),
        count as u64,
        ranged,
        explicit,
        hint.is_some(),
        &mut buf,
    )
    .unwrap();
    let mut r = Reader(&buf[..usize::try_from(n).unwrap()]);
    let out = ((r.num() != 0).then(|| r.text()), r.text());
    assert!(r.0.is_empty());
    out
}

pub(super) fn host_finding(
    ctx: &AdmissionContext<'_>,
    message: String,
    key: Option<String>,
    hint: Option<String>,
    ranges: Vec<(String, Range)>,
    text_lines: &mut Vec<String>,
) -> Diagnostic {
    let mut files = Vec::new();
    let mut rows = Vec::new();
    for (name, range) in &ranges {
        rows.extend([
            files.len() as u64,
            name.len() as u64,
            range.start as u64,
            range.end as u64,
            range.line as u64,
            range.column as u64,
        ]);
        files.extend_from_slice(name.as_bytes());
    }
    let mut order = vec![0; ranges.len()];
    let actual = key.as_deref().unwrap_or_default();
    let mut bytes = vec![
        0;
        64 + files.len()
            + ctx.host.len()
            + ctx.target.len()
            + message.len()
            + ranges.len() * (180 + 2 * actual.len())
    ];
    let n = k::xcli_admit_finding(
        &files,
        &rows,
        ctx.target.as_bytes(),
        ctx.host.as_bytes(),
        message.as_bytes(),
        actual.as_bytes(),
        key.is_some(),
        &mut order,
        &mut bytes,
    )
    .unwrap();
    let mut r = Reader(&bytes[..usize::try_from(n).unwrap()]);
    let mut diag = Diagnostic::new(ids::CHECK_FINDING, message);
    diag.actual = key;
    diag.expected = hint;
    let mut slots: Vec<_> = ranges.into_iter().map(|(_, r)| Some(r)).collect();
    assert_eq!(r.num(), order.len());
    text_lines.push(r.text());
    if let Some((&primary, rest)) = order.split_first() {
        diag = diag.range(slots[primary as usize].take().unwrap());
        for &i in rest {
            text_lines.push(r.text());
            diag = diag.related(slots[i as usize].take().unwrap(), r.text());
        }
    }
    assert!(r.0.is_empty());
    diag
}

fn host_style(key: &str) -> Option<(usize, &str)> {
    let mut index = [0];
    let name = k::xcli_admit_style(key.as_bytes(), &mut index).unwrap();
    (name != 0).then(|| (index[0] as usize, &key[name as usize..]))
}

fn pack_range(r: &Range) -> Vec<u8> {
    let mut data = Vec::with_capacity(32 + r.file.len());
    for i in [r.start, r.end, r.line, r.column] {
        data.extend((i as u64).to_le_bytes());
    }
    data.extend(r.file.as_bytes());
    data
}

pub(super) fn reported_host_style(
    previous: &[Diagnostic],
    key: Option<&str>,
    ranges: &[(String, Range)],
) -> bool {
    let Some((_, target)) = ranges.first() else {
        return false;
    };
    let wanted = pack_range(target);
    for diag in previous {
        let old = diag.actual.as_deref().unwrap_or_default();
        for range in diag
            .range
            .iter()
            .chain(diag.related.iter().map(|x| &x.range))
        {
            if k::xcli_admit_duplicate(
                key.unwrap_or_default().as_bytes(),
                old.as_bytes(),
                &wanted,
                &pack_range(range),
                ranges.len().try_into().unwrap(),
            )
            .unwrap()
            {
                return true;
            }
        }
    }
    false
}
