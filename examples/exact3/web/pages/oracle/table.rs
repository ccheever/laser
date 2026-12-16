use crate::ffi as k;
use exact_route::{Route, Table};

// Vary the optional domain independently of the tab and not-found flags.
// A Some(empty) domain is serialized, unlike None.
pub fn compare(i: usize, text: &str, dst: &mut [u8]) {
    let r = Route {
        name: text.into(),
        pattern: "/:id".into(),
        parent: (i % 3 == 1).then_some(i),
        tab: i % 2 == 0,
        notfound: i % 11 == 0,
        allowed_values: match i % 4 {
            0 => None,
            1 => Some(vec![]),
            _ => Some(vec!["".into(), text.into()]),
        },
    };
    let mut bytes = Vec::new();
    let mut ends = vec![0];
    let rows = [
        r.parent.map_or(u64::MAX, |n| n as u64),
        r.tab as u64,
        r.notfound as u64,
        r.allowed_values
            .as_ref()
            .map_or(u64::MAX, |v| v.len() as u64),
    ];
    for value in [&r.name, &r.pattern]
        .into_iter()
        .chain(r.allowed_values.iter().flatten())
    {
        bytes.extend_from_slice(value.as_bytes());
        ends.push(bytes.len() as u32);
    }
    let table = Table { routes: vec![r] };
    let expected = serde_json::to_vec(&table).unwrap();
    let n = k::web_pages_route_table(&bytes, &ends, &rows, dst).unwrap();
    assert_eq!(n, expected.len() as i64, "{table:?}");
    assert_eq!(&dst[..n as usize], expected, "{table:?}");
    segment(text, dst);

    // Corrupt an envelope while preserving valid UTF-8 in some cases.
    // The protocol consumes one exact envelope and no trailing whitespace.
    let mut reply = serde_json::to_vec(text).unwrap();
    match i % 6 {
        0 => {
            reply.pop();
        }
        1 => reply.push(b'x'),
        2 => reply.insert(1, 0),
        3 => reply.insert(1, 255),
        4 => reply.insert(1, b'"'),
        _ => {
            reply.extend(b"\"");
        }
    }
    let mut kind = [99];
    let result = k::web_pages_answer(&reply, &mut kind, dst).unwrap();
    assert!(
        serde_json::from_slice::<String>(&reply).is_err() && result < 0 && kind == [99],
        "{reply:?}: {result}"
    );
}

fn segment(text: &str, dst: &mut [u8]) {
    let expected = format!("Invalid static page segment {text:?} on route /p: bad");
    let mut catalog = [99];
    let n = k::web_pages_issue(
        1,
        text.as_bytes(),
        b"/p",
        b"bad",
        0,
        false,
        &mut catalog,
        dst,
    )
    .unwrap();
    assert_eq!(catalog, [4]);
    assert_eq!(n, expected.len() as i64, "{text:?}");
    assert_eq!(&dst[..n as usize], expected.as_bytes(), "{text:?}");
}

pub fn unicode() -> usize {
    let mut dst = [0; 128];
    let mut count = 0;
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        segment(c.encode_utf8(&mut [0; 4]), &mut dst);
        count += 1;
    }
    count
}
