use crate::{
    ah_k as k,
    ah_nv_loan::{loan, payload},
};

#[no_mangle]
pub extern "system" fn Java_exact_android_ExactNativeViewHost_nativeCapability() -> i32 {
    k::ah_jni_ExactNativeViewHost_nativeCapability().unwrap()
}

pub(crate) fn split_payload(s: &str) -> (&str, &str) {
    let result = k::ah_nv_split(s.as_bytes()).unwrap();
    let start = (result >> 32) as usize;
    (
        &s[..result as u32 as usize],
        if start != 0 { &s[start..] } else { "{}" },
    )
}

pub fn decode_native_views_tail(s: &[u8]) -> Option<NativeViewTail> {
    let mut dst = vec![0; s.len() / 2 + 3];
    let mut keys = vec![0; s.len() / 4];
    let mut order = vec![0; keys.len()];
    let n =
        k::ah_native_views_decode_native_views_tail(s, &mut dst, &mut keys, &mut order).unwrap();
    if n == 0 {
        return None;
    }
    let mut it = dst[..n as usize].iter().copied();
    let whole = it.next()? != 0;
    let nr = it.next()?;
    let count = it.next()?;
    let removals = it.by_ref().take(nr as usize).collect();
    let mut upserts = Vec::new();
    for _ in 0..count {
        let node = it.next()?;
        let mut string = || {
            let p = it.next().unwrap() as usize;
            let n = it.next().unwrap() as usize;
            std::str::from_utf8(&s[p..p + n]).unwrap().to_owned()
        };
        upserts.push(NativeViewTailRow {
            node,
            tag: string(),
            props_json: string(),
        });
    }
    Some(NativeViewTail {
        whole,
        removals,
        upserts,
    })
}

pub(crate) fn live_native_view_payload(s: &Snapshot, id: u32) -> Option<&str> {
    let (present, kind, text) = payload(s, id);
    k::ah_nv_payload(present, kind, Kind::NativeView as u32, text.len() as u32)
        .unwrap()
        .then_some(text)
}
pub(crate) fn rev_touches_native_view_paths(
    s: &Snapshot,
    live: &BTreeSet<u32>,
    flags: &BTreeMap<u32, (bool, bool)>,
    r: &Revision,
) -> bool {
    let (x, _) = loan(s, &Default::default(), Some(r), live, flags, &[]);
    k::ah_nv_touches(&x, &mut vec![0; x[9] as usize]).unwrap()
}
pub(crate) fn collect_native_view_flag_updates(
    s: &Snapshot,
    cover: &BTreeSet<u32>,
    rev: Option<&Revision>,
    live: &BTreeSet<u32>,
    flags: &BTreeMap<u32, (bool, bool)>,
) -> Vec<u32> {
    let (x, _) = loan(s, cover, rev, live, flags, &[]);
    let mut dirty = vec![0; x.len()];
    let n = k::ah_nv_paths(&x, false, &mut vec![0; x[9] as usize], &mut dirty).unwrap();
    assert_ne!(n, u32::MAX);
    dirty.truncate(n as usize);
    dirty
}
pub(crate) fn record_native_view_path_flags(
    s: &Snapshot,
    cover: &BTreeSet<u32>,
    live: &BTreeSet<u32>,
    flags: &mut BTreeMap<u32, (bool, bool)>,
) {
    let (x, _) = loan(s, cover, None, live, flags, &[]);
    let mut work = vec![0; x[9] as usize];
    assert_eq!(k::ah_nv_paths(&x, true, &mut work, &mut []).unwrap(), 0);
    flags.clear();
    for (i, bits) in work.into_iter().enumerate() {
        if bits & 8 != 0 {
            flags.insert(x[17 + i * 12], (bits & 16 != 0, bits & 32 != 0));
        }
    }
}
pub(crate) fn encode_native_views_tail(
    buf: &mut Vec<u8>,
    whole: bool,
    rev: Option<&Revision>,
    s: &Snapshot,
    entries: &[(u32, u8)],
    live: &mut BTreeSet<u32>,
) -> bool {
    let (x, data) = loan(
        s,
        &Default::default(),
        rev,
        live,
        &Default::default(),
        entries,
    );
    let mut work = vec![0; x[9] as usize];
    let mut dst = vec![0; 13 + 14 * work.len() + data.len()];
    let out = k::ah_nv_encode(&x, &data, whole, &mut work, &mut dst).unwrap();
    assert_ne!(out, u64::MAX);
    live.clear();
    for (i, bits) in work.into_iter().enumerate() {
        if bits & 1 != 0 {
            live.insert(x[17 + i * 12]);
        }
    }
    buf.extend_from_slice(&dst[..out as u32 as usize]);
    out >> 32 != 0
}
