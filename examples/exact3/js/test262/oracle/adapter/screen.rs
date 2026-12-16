fn context(tag: u32, name: &str, detail: &str) -> String {
    let mut dst = vec![0; (name.len() + detail.len() + 40).min(u32::MAX as usize)];
    let n = crate::ffi::t262_context(tag, name.as_bytes(), detail.as_bytes(), &mut dst).unwrap();
    assert_ne!(n, u32::MAX);
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}

fn exclusion(path: &str, p: &crate::Profile, m: &Meta) -> Option<String> {
    use crate::ffi::{t262_screen, T262Row, T262Span};
    let mut data = Vec::new();
    let mut rows = Vec::new();
    let mut offer = |tag, text: &str| {
        let lo = u32::try_from(data.len()).unwrap();
        data.extend_from_slice(text.as_bytes());
        rows.push(T262Row {
            tag,
            key: T262Span {
                lo,
                hi: data.len().try_into().unwrap(),
            },
        });
    };
    for s in p.unsupported_prefixes {
        offer(0, s)
    }
    for s in p.unsupported {
        offer(1, s)
    }
    for s in &m.features {
        offer(2, s)
    }
    let i = t262_screen(path.as_bytes(), &data, &rows).unwrap();
    rows.get(i as usize).map(|r| {
        std::str::from_utf8(&data[r.key.lo as usize..r.key.hi as usize])
            .unwrap()
            .to_owned()
    })
}
