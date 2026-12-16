// Exercise the production file-map ABI against head.rs::apply_statuses.
// Both the map conversion and the Rust body come from their owners.
use crate::ffi as k;
use file_map::{flat, unflat};
use serde_json::{json, to_vec, Value};
use std::collections::BTreeMap;
#[path = "../../shared/adapter/file_map.rs"]
mod file_map;
include!(env!("APPLY_STATUSES"));

pub fn compare(i: usize, text: &str) -> bool {
    let mut raw = match i % 17 {
        0 => b"[{\"document\":\"a\",\"document\":null,\"status\":9}]".to_vec(),
        1 => b"[{\"document\":\"x\",\"docum\\u0065nt\":\"a\",\"status\":[1]}]".to_vec(),
        2 => b" [ null , 2, {\"redirect\":null,\"document\":\"a\"} ] ".to_vec(),
        3 => b"[1,]".to_vec(),
        4 => b"{}".to_vec(),
        5 => b"[]".to_vec(),
        6 => b"[{\"document\":{\"document\":\"a\"}}]".to_vec(),
        7 => b"[\n\"unterminated".to_vec(),
        8 => b"[{\"document\":\"a\",\"status\":-0.0}]".to_vec(),
        9 => b"[{}] trailing".to_vec(),
        10 => b"[{\"a\":{\"redirect\":true},\"document\":\"a\"}]".to_vec(),
        _ => to_vec(&json!([{"document":text,"status":0},{"url":text,"document":"a"}])).unwrap(),
    };
    if i % 13 == 0 {
        let at = (i / 13) % raw.len();
        raw[at] = (i / 169) as u8;
    }
    let mut dst = [0; 2048];
    let mut tape = [0; 2048];
    let mut draft = [0; 2048];
    let mut canon = [0; 2048];
    let n = k::web_pages_routes(&raw, &mut tape, &mut dst).unwrap();
    match serde_json::from_slice::<Vec<Value>>(&raw) {
        Ok(rows) => assert_eq!(&dst[..n as usize], to_vec(&rows).unwrap(), "{raw:?}"),
        Err(_) => assert!(n < 0, "{raw:?}"),
    }
    let mut files = BTreeMap::from([("a.bin".into(), vec![255, 0]), ("z".into(), vec![])]);
    if i % 31 != 0 {
        files.insert("routes.json".into(), raw.clone());
    }
    let mut statuses = BTreeMap::new();
    if i % 23 != 0 {
        statuses.insert("a".into(), 201u16);
        statuses.insert(text.to_string(), i as u16);
        if i % 2 == 0 {
            statuses.insert("404.html".into(), 404);
        }
    }
    let mut keys = Vec::new();
    let mut ends = vec![0];
    let mut values = Vec::new();
    for (name, &status) in &statuses {
        keys.extend(name.as_bytes());
        ends.push(keys.len() as u32);
        values.push(u32::from(status));
    }
    let source = flat(&files);
    let n = k::web_pages_apply(
        &source, &keys, &ends, &values, &mut tape, &mut draft, &mut canon, &mut dst,
    )
    .unwrap();
    let wide = (i < 4096 && files.contains_key("routes.json") && !statuses.is_empty())
        .then(|| crate::width::wide_statuses(&raw, &statuses, 1 + i % 7));
    let expected = apply_statuses(&mut files, statuses.clone());
    if let Some(result) = wide {
        assert_eq!(
            result,
            expected
                .as_ref()
                .map(|_| files["routes.json"].clone())
                .map_err(Clone::clone)
        );
    }
    if let Err(message) = expected {
        assert_eq!(n, -2, "{raw:?}");
        let len = k::web_pages_json_error(&raw, &mut dst).unwrap();
        assert_eq!(&dst[..len as usize], message.as_bytes(), "{raw:?}");
        return false;
    }
    if n == 0 {
        assert_eq!(flat(&files), source);
        assert_eq!(expected.unwrap(), statuses, "{raw:?}");
    } else {
        assert!(n > 0, "{raw:?} {n}");
        assert!(expected.unwrap().is_empty());
        assert_eq!(unflat(&dst[..n as usize]), files, "{raw:?}");
    }
    true
}

pub fn entries(i: usize, url: &str) {
    let mut raw = to_vec(&json!([url, "", url])).unwrap();
    match i % 6 {
        0 => raw = to_vec(&json!([url, null])).unwrap(),
        1 => raw = to_vec(&json!({ "x":url })).unwrap(),
        2 => raw.pop().map(|_| ()).unwrap(),
        3 => raw.push(0),
        4 => raw[2] = 255,
        _ => (),
    }
    let mut ends = [0; 4];
    let mut dst = [0; 1024];
    let n = k::web_pages_entries(&raw, &mut ends, &mut dst).unwrap();
    match serde_json::from_slice::<Vec<Value>>(&raw) {
        Ok(rows) => {
            let mut start = 0;
            for (j, row) in rows.iter().enumerate() {
                if let Some(s) = row.as_str() {
                    let end = ends[j] as usize;
                    assert_eq!(&dst[start..end], s.as_bytes(), "{raw:?}");
                    start = end;
                } else {
                    assert_eq!(ends[j], u32::MAX);
                    assert_eq!(n, j as i64 + 1);
                    return;
                }
            }
            assert_eq!(n, rows.len() as i64);
        }
        Err(_) => assert!(n < 0, "{raw:?}"),
    }
}
