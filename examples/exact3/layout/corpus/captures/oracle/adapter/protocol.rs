pub fn request(
    documents: &[&crate::document::Node],
    calc: bool,
    names: Option<&[&str]>,
) -> Vec<u8> {
    let mut data = Vec::new();
    let mut ends = Vec::new();
    for doc in documents {
        data.extend_from_slice(doc.browser_html_as(calc).as_bytes());
        ends.push(data.len().try_into().unwrap());
    }
    for name in names.unwrap_or_default() {
        data.extend_from_slice(name.as_bytes());
        ends.push(data.len().try_into().unwrap());
    }
    let mut dst = vec![0; 64 + data.len() * 6 + ends.len() * 3];
    let n = k::lc_browser_request(
        &data,
        &ends,
        documents.len().try_into().unwrap(),
        names.is_some(),
        &mut dst,
    )
    .unwrap();
    dst.truncate(usize::try_from(n).unwrap());
    dst
}

fn invalid(s: &str) -> String {
    let mut msg = vec![0; 256];
    let n = k::lc_browser_error(s.as_bytes(), &mut msg).unwrap();
    msg.truncate(usize::try_from(n).unwrap());
    String::from_utf8(msg).unwrap()
}

fn decode(s: &str, counts: &[u32], strict: bool) -> Result<(Vec<u32>, Vec<i32>, Vec<u8>), String> {
    let mut index = vec![0; counts.len() * 3];
    let mut words = vec![
        0;
        s.len()
            .saturating_mul(5)
            .saturating_add(19)
            .min(u32::MAX as usize)
    ];
    let mut diagnostics = vec![0; s.len() + 64 * counts.len()];
    let mut msg = vec![0; s.len() + 128];
    loop {
        let n = k::lc_browser_capture_candidates(
            s.as_bytes(),
            counts,
            strict,
            &mut vec![0; s.len()],
            &mut vec![0; s.len()],
            &mut vec![0; s.len()],
            &mut index,
            &mut words,
            &mut diagnostics,
            &mut msg,
        )
        .unwrap();
        if n == -2 {
            return Err(invalid(s));
        }
        if n == -1 {
            let cap = words.len().saturating_mul(2).min(u32::MAX as usize);
            if cap == words.len() {
                return Err("browser tape full".into());
            }
            words.resize(cap, 0);
            continue;
        }
        if n != 0 {
            msg.truncate(n as usize);
            return Err(String::from_utf8(msg).unwrap());
        }
        break;
    }
    let mut dst = vec![
        0;
        words
            .len()
            .saturating_add(counts.len())
            .min(u32::MAX as usize)
    ];
    let used = k::lc_browser_collect(&words, &mut index, &mut dst).unwrap();
    dst.truncate(usize::try_from(used).unwrap());
    Ok((index, dst, diagnostics))
}

pub fn candidates(
    s: &str,
    counts: &[u32],
    strict: bool,
) -> Result<Vec<Result<Frames, String>>, String> {
    let (index, words, diagnostics) = decode(s, counts, strict)?;
    Ok(index
        .chunks_exact(3)
        .map(|row| {
            let first = row[1] as usize;
            let end = first + row[2] as usize;
            if row[0] == 1 {
                return Err(String::from_utf8(diagnostics[first..end].to_vec()).unwrap());
            }
            Ok(unpack(&words[first..end]))
        })
        .collect())
}
pub type Styles = Vec<Vec<Vec<Option<String>>>>;
pub fn computed(s: &str) -> Result<Styles, String> {
    let mut lengths = vec![0; s.len()];
    let mut bytes = vec![0; s.len()];
    let n = k::lc_browser_computed(
        s.as_bytes(),
        &mut vec![0; s.len()],
        &mut lengths,
        &mut bytes,
    )
    .unwrap();
    if n == -2 {
        return Err(invalid(s));
    }
    if n == -3 {
        let mut msg = vec![0; 256 + 6 * s.len()];
        let n =
            k::lc_browser_computed_error(s.as_bytes(), &mut vec![0; s.len()], &mut msg).unwrap();
        msg.truncate(usize::try_from(n).unwrap());
        return Err(String::from_utf8(msg).unwrap());
    }
    let mut sizes = lengths[..usize::try_from(n).unwrap()].iter().copied();
    let mut at = 0;
    let mut docs = Vec::new();
    for _ in 0..sizes.next().unwrap() {
        let mut doc = Vec::new();
        for _ in 0..sizes.next().unwrap() {
            let mut row = Vec::new();
            for _ in 0..sizes.next().unwrap() {
                let size = sizes.next().unwrap();
                row.push((size != u32::MAX).then(|| {
                    let start = at;
                    at += size as usize;
                    std::str::from_utf8(&bytes[start..at]).unwrap().to_owned()
                }));
            }
            doc.push(row);
        }
        docs.push(doc);
    }
    assert!(sizes.next().is_none());
    Ok(docs)
}
