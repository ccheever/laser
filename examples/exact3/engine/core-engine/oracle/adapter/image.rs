use alloc::collections::BTreeMap;
use exact_core_plan::kept::{KeptEntry, KeptImage};
use exact_plan::{Plan, TypesId, Value};
use ce_bindings as k;

// Project only the typed values needed by the stock boot interface.
// K admits each value against the resource, type and list maximum.
pub(super) fn decode(plan: &Plan, bytes: &[u8], account: Option<&str>) -> Option<KeptImage> {
    let room = k::ce_image_room(bytes.len() as u64).unwrap();
    if room == u32::MAX {
        return None;
    }
    let mut rows = vec![0; room as usize];
    let (types, fields, mut names) = cd_tables(plan);
    let mut resources = Vec::new();
    for row in &plan.resources {
        let id = u32::try_from(names.len()).unwrap();
        let name = plan.str(row.name);
        names.extend(u32::try_from(name.len()).unwrap().to_le_bytes());
        names.extend_from_slice(name.as_bytes());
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
            value: Value::from_bytes(slice(r[7], r[8])).expect("K admitted malformed value"),
        };
        assert!(entries.insert(text(r[0], r[1]), entry).is_none());
    }
    Some(KeptImage { account_key: account.map(str::to_owned), entries })
}
