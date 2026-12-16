use alloc::collections::BTreeMap;
use exact_core_plan::kept::{KeptEntry, KeptImage};
use exact_plan::{Plan, TypesId, Value};
use ce_bindings as k;

fn cd_text(out: &mut Vec<u8>, s: &str) {
    out.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    out.extend(s.as_bytes());
}

// Project only the typed values needed by the stock boot interface.
// K admits each value against the resource, type and list maximum.
pub(super) fn decode(plan: &Plan, bytes: &[u8], account: Option<&str>) -> Option<KeptImage> {
    let room = k::ce_image_room(bytes.len() as u64).unwrap();
    if room == u32::MAX || k::ce_image_begin(account.unwrap_or_default().len() as u64).unwrap() == 0 {
        return None;
    }
    let mut rows = vec![0; room as usize];
    let (types, fields, mut names) = cd_tables(plan);
    let mut resources = Vec::new();
    for row in &plan.resources {
        let id = u32::try_from(names.len()).unwrap();
        let name = plan.str(row.name);
        cd_text(&mut names, name);
        let fetch = plan.fetch_named(plan.str(row.source));
        let mut flags = row.keep as u32 | ((row.transient as u32) << 1)
            | ((fetch.is_some() as u32) << 2);
        if let Some(fetch) = fetch {
            for (_, value) in plan.fetch_parts(fetch.headers) {
                flags = k::ce_image_header(flags, value.as_bytes()).unwrap();
            }
        }
        resources.extend([id, row.ty.0, flags, row.each.len]);
    }
    let n = k::ce_image_decode(
        bytes, account.unwrap_or_default().as_bytes(), account.is_some(),
        &types, &fields, &resources, &names, &mut rows,
    ).unwrap();
    if n == u32::MAX {
        return None;
    }

    let mut entries = BTreeMap::new();
    let slice = |at: u32, len: u32| &bytes[at as usize..at as usize + len as usize];
    let text = |at, len| core::str::from_utf8(slice(at, len)).unwrap().to_owned();
    let validator = |at, len| (len != 0).then(|| text(at, len));
    for r in rows[..9 * n as usize].chunks_exact(9) {
        let entry = KeptEntry {
            key: slice(r[2], 32).try_into().unwrap(),
            etag: validator(r[3], r[4]),
            last_modified: validator(r[5], r[6]),
            value: decoded_value(slice(r[7], r[8])),
        };
        assert!(entries.insert(text(r[0], r[1]), entry).is_none());
    }
    Some(KeptImage { account_key: account.map(str::to_owned), entries })
}

pub(super) fn encode(image: &KeptImage) -> Vec<u8> {
    let account = image.account_key.as_deref().unwrap_or_default();
    let header = k::ce_image_begin(account.len() as u64).unwrap();
    let len = header as u32;
    let mut dst = vec![0; len as usize];
    if len == 0 {
        return dst;
    }
    let mut pos = k::cd_kept_begin(account.as_bytes(), &mut dst).unwrap();
    assert_eq!(pos, len);
    let count_at = (header >> 32) as u32;
    for (name, entry) in &image.entries {
        let etag = entry.etag.as_deref().unwrap_or_default();
        let modified = entry.last_modified.as_deref().unwrap_or_default();
        let value = encoded_value(&entry.value);
        let next = k::ce_image_reserve(
            pos, name.len() as u64, etag.len() as u64, modified.len() as u64, value.len() as u64,
        ).unwrap();
        assert_ne!(next, u32::MAX);
        if next == pos {
            continue;
        }
        dst.resize(next as usize, 0);
        pos = k::cd_kept_append(
            &mut dst, pos, count_at, name.as_bytes(), &entry.key, etag.as_bytes(),
            modified.as_bytes(), &value,
        ).unwrap();
        assert_eq!(pos, next);
    }
    dst
}

#[allow(dead_code)]
mod transport {
    include!("ce_image_transport.rs");
}

// The plan transport uses postorder for both directions. Its tags and
// identities describe typed objects and are independent of the wire.
fn loan(mut call: impl FnMut(&mut [u8]) -> u32) -> Vec<u8> {
    let mut dst = vec![0; 128];
    let n = call(&mut dst);
    assert_ne!(n, u32::MAX);
    if n as usize > dst.len() {
        dst.resize(n as usize, 0);
        assert_eq!(call(&mut dst), n);
    }
    dst.truncate(n as usize);
    dst
}

fn encoded_value(value: &Value) -> Vec<u8> {
    let input = transport::input(value);
    loan(|dst| k::ce_image_value(&input, dst).unwrap())
}

fn take<const N: usize>(src: &mut &[u8]) -> [u8; N] {
    let (a, b) = src.split_first_chunk().unwrap();
    *src = b;
    *a
}

fn decoded_value(bytes: &[u8]) -> Value {
    let mut status = [0; 6];
    let events = loan(|output| {
        k::plan_values_decode_abi(bytes, u64::MAX, u64::MAX, true, &mut status, output).unwrap()
    });
    assert_eq!(&status[..2], &[bytes.len() as u64, 0]);
    let mut held = BTreeMap::<u64, Value>::new();
    let mut stack = Vec::new();
    let mut src = events.as_slice();
    while !src.is_empty() {
        let [tag] = take(&mut src);
        let id = match tag {
            2 | 5 | 6 | 7 => u64::from_le_bytes(take(&mut src)),
            _ => 0,
        };
        let v = match tag {
            0 => Value::Number(f64::from_le_bytes(take(&mut src))),
            1 => Value::Bool(take::<1>(&mut src) != [0]),
            2 | 3 => {
                let n = u32::from_le_bytes(take(&mut src)) as usize;
                let text = core::str::from_utf8(&src[..n]).unwrap();
                src = &src[n..];
                if tag == 3 {
                    Value::str(text)
                } else {
                    held.entry(id).or_insert_with(|| Value::str(text)).clone()
                }
            }
            4 => Value::Unit,
            5 if id == 0 => Value::NONE,
            5 => Value::some(stack.pop().unwrap()),
            6 | 7 => {
                let n = u32::from_le_bytes(take(&mut src)) as usize;
                let items = stack.drain(stack.len() - n..);
                held.entry(id).or_insert_with(|| {
                    if tag == 6 { Value::List(items.into()) } else { Value::Record(items.into()) }
                }).clone()
            }
            other => panic!("bad plan event {other}"),
        };
        stack.push(v);
    }
    assert_eq!(stack.len(), 1);
    stack.pop().unwrap()
}
