pub(crate) use web_pages_k::ffi as k;
use web_pages_k::route::ffi::route_run;

pub(crate) fn text(mut f: impl FnMut(&mut [u8]) -> Result<i64, k::LaserError>) -> String {
    let mut bytes = vec![0; 128];
    loop {
        let n = f(&mut bytes).unwrap();
        if n == -1 {
            bytes.resize(grow(bytes.len()), 0);
        } else {
            let len = usize::try_from(n).unwrap();
            assert!(len <= bytes.len());
            bytes.truncate(len);
            return String::from_utf8(bytes).unwrap();
        }
    }
}

pub(crate) const MAX: usize = u32::MAX as usize;

pub(crate) fn grow(n: usize) -> usize {
    n.saturating_mul(2).min(MAX)
}

pub(crate) fn pack<'a>(items: impl Iterator<Item = &'a str>) -> Option<(Vec<u8>, Vec<u32>)> {
    let rows: Vec<_> = items.collect();
    let size = rows
        .iter()
        .try_fold(0usize, |n, s| n.checked_add(s.len()))?;
    if size > MAX || rows.len() >= MAX {
        return None;
    }
    let mut data = Vec::with_capacity(size);
    let mut ends = Vec::with_capacity(rows.len() + 1);
    ends.push(0);
    for s in rows {
        data.extend_from_slice(s.as_bytes());
        ends.push(data.len() as u32);
    }
    Some((data, ends))
}

// Only for consumers of order and equality. K sorts each next fragment
// prefixed with the previous rank. Hex preserves unsigned byte order,
// even when a fragment ends inside a multibyte scalar.
pub(crate) fn keys<'a>(items: impl Iterator<Item = &'a str>) -> (Vec<u8>, Vec<u32>) {
    let rows: Vec<_> = items.collect();
    if let Some(table) = pack(rows.iter().copied()) {
        return table;
    }
    ranked(&rows, 65536)
}

pub(crate) fn ranked(rows: &[&str], chunk: usize) -> (Vec<u8>, Vec<u32>) {
    use std::fmt::Write;
    let n = rows.len();
    let width = chunk.min((MAX / 2 / n.max(1)).saturating_sub(8) / 2).max(1);
    let mut ranks = vec![0; n + 1];
    let longest = rows.iter().map(|s| s.len()).max().unwrap_or(0);
    for start in (0..longest).step_by(width) {
        let words: Vec<_> = rows
            .iter()
            .zip(&ranks)
            .map(|(s, r)| {
                let mut key = format!("{r:08x}");
                for byte in s.as_bytes()[start.min(s.len())..].iter().take(width) {
                    write!(key, "{byte:02x}").unwrap();
                }
                key
            })
            .collect();
        let (mut bytes, mut ends) = pack(words.iter().map(String::as_str)).unwrap();
        let mut ids = vec![0; n];
        let unique =
            usize::try_from(k::web_pages_enumerate(&bytes, &ends, &mut ids).unwrap()).unwrap();
        for &i in &ids[..unique] {
            bytes.extend_from_slice(words[i as usize].as_bytes());
            ends.push(bytes.len().try_into().unwrap());
        }
        assert_eq!(
            k::web_pages_status_map(&bytes, &ends, &vec![1; n], &mut ranks).unwrap(),
            0
        );
        assert!(ranks[..n].iter().all(|&x| x != 0));
    }
    let codes: Vec<_> = ranks[..n].iter().map(|r| format!("{r:08x}")).collect();
    pack(codes.iter().map(String::as_str)).unwrap()
}

// Each fragment is separately quoted by K. Concatenating the string
// interiors is valid only at UTF-8 boundaries. Ask K for a one-row
// template with the same query presence, then substitute just that field.
fn wide_row(
    out: &mut Vec<u8>,
    url: &str,
    index: usize,
    cold: bool,
    independent: bool,
    limit: usize,
) {
    let token = if url.contains('?') { "?" } else { "" };
    let mut template = [0; 192];
    let n = k::web_pages_prepend(
        b"[]",
        token.as_bytes(),
        &[0, token.len() as u32],
        index as u64,
        cold,
        independent,
        &mut template,
    )
    .unwrap() as usize;
    out.extend_from_slice(&template[1..n - 3 - token.len()]);
    let mut rest = url;
    while !rest.is_empty() {
        let end = rest.floor_char_boundary(limit.max(4).min(rest.len()));
        let mut piece = vec![0; 64 + 6 * end];
        let count =
            k::web_pages_row(0, rest[..end].as_bytes(), b"", false, &mut piece).unwrap() as usize;
        let start = br#"{"document":"","url":""#.len();
        out.extend_from_slice(&piece[start..count - 2]);
        rest = &rest[end..];
    }
    out.extend_from_slice(&template[n - 3..n - 1]);
}

// Use one K match per path segment if even a single redirect pair
// exceeds the carrier. Keep empty segments and the root distinct.
fn segment_match(url: &str, pattern: &str, chunk: usize) -> bool {
    fn parts(s: &str) -> impl Iterator<Item = &str> {
        let path = s.split('?').next().unwrap();
        (path != "/")
            .then_some(path)
            .into_iter()
            .flat_map(|p| p.trim_start_matches('/').split('/'))
    }
    let mut a = parts(url);
    let mut b = parts(pattern);
    loop {
        let (x, y) = match (a.next(), b.next()) {
            (Some(x), Some(y)) => (x, y),
            (None, None) => return true,
            _ => return false,
        };
        let (ranks, _) = ranked(&[x, y], chunk);
        let key = std::str::from_utf8(&ranks).unwrap();
        let u = if x.is_empty() { "" } else { &key[..8] };
        let p = if y.starts_with(':') {
            ":"
        } else if y.is_empty() {
            ""
        } else {
            &key[8..]
        };
        let (bytes, ends) = pack([u, p].into_iter()).unwrap();
        if k::web_pages_continuity(&bytes, &ends, 1, 1, &mut [0]).unwrap() != 0 {
            return false;
        }
    }
}

// Exact membership uses compact keys. Pattern matching always receives
// the original text. Map each surviving index back into the previous set.
pub(crate) fn lost(
    old: &[String],
    current: &[String],
    literal: &[String],
    patterns: &[String],
    fragment: Option<usize>,
) -> Vec<u32> {
    let strings: Vec<_> = old
        .iter()
        .chain(current)
        .chain(literal)
        .map(String::as_str)
        .collect();
    let (bytes, ends) = match fragment {
        Some(n) => ranked(&strings, n),
        None => keys(strings.iter().copied()),
    };
    let mut ids = vec![0; old.len()];
    let count = k::web_pages_continuity(
        &bytes,
        &ends,
        old.len() as u32,
        strings.len() as u32,
        &mut ids,
    )
    .unwrap();
    ids.truncate(usize::try_from(count).unwrap());
    for pattern in patterns {
        ids.retain(|&i| {
            let url = &old[i as usize];
            if let Some(n) = fragment {
                return !segment_match(url, pattern, n);
            }
            let Some((bytes, ends)) = pack([url.as_str(), pattern.as_str()].into_iter()) else {
                return !segment_match(url, pattern, 65536);
            };
            k::web_pages_continuity(&bytes, &ends, 1, 1, &mut [0]).unwrap() == 1
        });
    }
    ids
}

// Admission reuses the K equality/limit check. Keep uncompressed URLs
// between insertions because a later key can split any prefix group.
pub(crate) fn wide_entry(items: &[String], url: &str, state: [u64; 2], chunk: usize) -> i32 {
    let input: Vec<_> = items.iter().map(String::as_str).chain([url]).collect();
    let (data, ends) = ranked(&input, chunk);
    let end = ends[items.len()] as usize;
    k::web_pages_entry(
        &data[..end],
        &ends[..=items.len()],
        &data[end..],
        state[0],
        state[1],
    )
    .unwrap()
}

// For an oversized JSON carrier, the host exposes the rows individually.
// Pass document names, a synthetic 404 lookup and status keys in one
// ordering domain. The rank of "404.html" is not itself the literal.
pub(crate) fn wide_statuses(
    raw: &[u8],
    statuses: &std::collections::BTreeMap<String, u16>,
    chunk: usize,
) -> Result<Vec<u8>, String> {
    use serde_json::{json, Value};
    let mut value: Value = serde_json::from_slice(raw).map_err(|e| e.to_string())?;
    if let Some(rows) = value.as_array_mut() {
        let names: Vec<_> = rows
            .iter()
            .map(|row| row.get("document").and_then(Value::as_str))
            .collect();
        let mut flags: Vec<_> = rows
            .iter()
            .zip(&names)
            .map(|(row, name)| u8::from(row.get("redirect").is_none() && name.is_some()))
            .collect();
        flags.push(1);
        let input: Vec<_> = names
            .iter()
            .map(|x| x.unwrap_or(""))
            .chain(["404.html"])
            .chain(statuses.keys().map(String::as_str))
            .collect();
        let (bytes, ends) = ranked(&input, chunk);
        let mut ids = vec![0; flags.len() + 1];
        assert_eq!(
            k::web_pages_status_map(&bytes, &ends, &flags, &mut ids).unwrap(),
            0
        );
        let values: Vec<_> = statuses.values().copied().collect();
        for (row, &id) in rows.iter_mut().zip(&ids) {
            if id != 0 {
                row["status"] = json!(values[id as usize - 1]);
            }
        }
        let id = ids[rows.len()];
        if id != 0 {
            rows.push(
                json!({"notfound":true,"document":"404.html","status":values[id as usize-1]}),
            );
        }
    }
    serde_json::to_vec(&value).map_err(|e| e.to_string())
}

pub(crate) fn prepend(
    existing: Vec<u8>,
    items: &[(String, String)],
    first: usize,
    cold: bool,
    independent: bool,
    budget: usize,
) -> Vec<u8> {
    // Budget for worst-case escaping and the fixed row fields. Process
    // contiguous spans from the right so K's reverse order is global.
    let mut out = vec![b'['];
    let mut end = items.len();
    while end != 0 {
        if items[end - 1].0.len().saturating_mul(6).saturating_add(128) > budget {
            end -= 1;
            if out.len() > 1 {
                out.push(b',');
            }
            wide_row(
                &mut out,
                &items[end].0,
                first + end,
                cold,
                independent,
                (budget / 6).min(65536),
            );
            continue;
        }
        let mut start = end;
        let mut room = budget;
        while start > 0 {
            let cost = items[start - 1]
                .0
                .len()
                .saturating_mul(6)
                .saturating_add(128);
            if cost > room && start != end {
                break;
            }
            room = room.saturating_sub(cost);
            start -= 1;
        }
        let (urls, ends) = pack(items[start..end].iter().map(|p| p.0.as_str())).unwrap();
        let mut piece = vec![0; 128];
        loop {
            let n = k::web_pages_prepend(
                b"[]",
                &urls,
                &ends,
                (first + start) as u64,
                cold,
                independent,
                &mut piece,
            )
            .unwrap();
            if n == -1 {
                piece.resize(grow(piece.len()), 0);
                continue;
            }
            piece.truncate(usize::try_from(n).unwrap());
            break;
        }
        if out.len() > 1 {
            out.push(b',');
        }
        out.extend_from_slice(&piece[1..piece.len() - 1]);
        end = start;
    }
    if existing.len() > 2 && out.len() > 1 {
        out.push(b',');
    }
    out.extend_from_slice(&existing[1..]);
    out
}

// The route owner supplies the typed table. K encodes the request,
// executes it and validates the completed success or error envelope.
fn route(table: Option<&[u8]>, name: &str, arg: &str) -> Result<String, String> {
    let input = text(|dst| {
        k::web_pages_request(
            table.is_some(),
            table.unwrap_or_default(),
            name.as_bytes(),
            arg.as_bytes(),
            dst,
        )
    });
    let mut size = 1024;
    loop {
        let mut out = vec![0; size];
        let mut words = vec![0; size];
        let n = route_run(input.as_bytes(), &mut out, &mut words).unwrap();
        if n > 0 {
            let mut kind = [u32::MAX];
            let value = text(|dst| k::web_pages_answer(&out[..n as usize], &mut kind, dst));
            return match kind[0] {
                0 => Ok(value),
                1 => Err(value),
                _ => unreachable!(),
            };
        }
        size = grow(size);
    }
}

pub(crate) fn canonical(url: &str) -> String {
    if url.len() > MAX / 16 {
        return exact_route::canonical(url);
    }
    route(None, "", url).unwrap()
}

pub(crate) fn path(table: &[u8], name: &str, value: &str) -> Result<String, String> {
    route(Some(table), name, value)
}

pub(crate) fn row(tag: u32, url: &str, file: &str, independent: bool) -> serde_json::Value {
    let json = text(|dst| k::web_pages_row(tag, url.as_bytes(), file.as_bytes(), independent, dst));
    serde_json::from_str(&json).unwrap()
}
