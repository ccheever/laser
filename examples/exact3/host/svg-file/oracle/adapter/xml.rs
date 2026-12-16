use crate::ffi;

fn scan(s: &str, mode: u32, limit: usize) -> Result<Tokens, Error> {
    let mut pages = crate::Pages::with_page(
        s.as_bytes(),
        mode == 1,
        if mode == 2 { usize::MAX } else { crate::PAGE },
    )?;
    let s = std::str::from_utf8(&pages.tape).unwrap();
    let mut dst = vec![0; crate::scan_capacity(s.len())?];
    let mut rows = vec![0; 96];
    let mut meta = [0; 5];
    loop {
        match ffi::svg_xml(
            s.as_bytes(),
            mode,
            limit as u64,
            &mut dst,
            &mut rows,
            &mut meta,
        )
        .unwrap()
        {
            0 => break,
            1 => rows.resize(crate::next_capacity(rows.len())?, 0),
            _ => {
                return Err(Error::at(
                    meta[3] as usize,
                    String::from_utf8(dst[..meta[4] as usize].to_vec()).unwrap(),
                ))
            }
        }
    }
    pages.relocate(&dst, &rows[..meta[0] as usize]);
    let s = std::str::from_utf8(&pages.tape).unwrap();
    let raw = |a: u32, b: u32| s[a as usize..b as usize].to_owned();
    let value = |a: u32, b: u32| {
        std::str::from_utf8(&dst[a as usize..b as usize])
            .unwrap()
            .to_owned()
    };
    let mut events = vec![];
    if mode == 2 {
        events.push(Event::Text(value(0, meta[1])));
    }
    for r in rows[..meta[0] as usize].chunks_exact(6) {
        let line = r[1] as usize;
        match r[0] {
            1 | 2 => events.push(Event::Start {
                name: raw(r[2], r[3]),
                attrs: vec![],
                empty: r[0] == 2,
                line,
            }),
            3 => events.push(Event::End {
                name: raw(r[2], r[3]),
                line,
            }),
            4 => {
                let Some(Event::Start { attrs, .. }) = events.last_mut() else {
                    unreachable!()
                };
                attrs.push((raw(r[2], r[3]), value(r[4], r[5])));
            }
            5 => events.push(Event::Text(pages.value(&dst, r[2], r[3]).into_owned())),
            _ => unreachable!(),
        }
    }
    Ok(Tokens {
        events,
        has_doctype: meta[2] & 1 != 0,
        has_cdata: meta[2] & 2 != 0,
    })
}

pub fn tokenize(text: &str) -> Result<Tokens, Error> {
    tokenize_within(text, 1048576)
}
fn tokenize_within(text: &str, limit: usize) -> Result<Tokens, Error> {
    scan(text, 0, limit)
}
pub fn root_tag(text: &str) -> Option<(String, Vec<(String, String)>)> {
    match scan(text, 1, 1048576).ok()?.events.into_iter().next()? {
        Event::Start { name, attrs, .. } => Some((name, attrs)),
        _ => None,
    }
}
pub fn decode(raw: &str, line: usize) -> Result<String, Error> {
    let mut out = String::new();
    let mut rest = raw;
    while rest.len() > crate::PAGE {
        let mut n = crate::PAGE;
        let cut = loop {
            if n == rest.len() {
                break n;
            }
            let i = ffi::svg_decode_cut(&rest.as_bytes()[..n]).unwrap() as usize;
            if i != 0 {
                break i;
            }
            n = crate::next_capacity(n)?.min(rest.len());
        };
        out.push_str(&one_decode(&rest[..cut], line)?);
        rest = &rest[cut..];
    }
    let tail = one_decode(rest, line)?;
    if out.is_empty() {
        return Ok(tail);
    }
    out.push_str(&tail);
    Ok(out)
}

fn one_decode(raw: &str, line: usize) -> Result<String, Error> {
    let tokens = scan(raw, 2, 0).map_err(|mut e| {
        e.line = line;
        e
    })?;
    let Event::Text(text) = tokens.events.into_iter().next().unwrap() else {
        unreachable!()
    };
    Ok(text)
}
