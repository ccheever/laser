// Both the pose directory and order chunks lend canonical bytes through
// the same u32 ABI. RcStorageKey.size describes the first loan. The
// backing allocation supplies the extent of subsequent pieces.
use crate::rc_native as k;
pub(super) const CAP: usize = u32::MAX as usize;
pub(super) fn head(key: &[u8]) -> &[u8] {
    &key[..key.len().min(CAP)]
}

pub(super) fn retain(
    names: &mut [k::RcStorageKey],
    at: u32,
    dst: &mut [u8],
    view: u64,
    kind: u32,
    a: u32,
    b: u32,
    key: &[u8],
) {
    assert_eq!(dst.len(), key.len());
    let first = head(key);
    let (begin, rest) = dst.split_at_mut(first.len());
    assert!(k::rc_storage_keep(names, at, begin, view, kind, a, b, first).unwrap());
    for (out, src) in rest.chunks_mut(CAP).zip(key[first.len()..].chunks(CAP)) {
        assert!(k::rc_storage_transfer(out, src, 0).unwrap());
    }
}

// Until both keys end, the part numbers must tie. Equal byte prefixes
// advance together, including an empty last loan on just one side.
pub(super) fn compare(
    a_sort: u64,
    a_kind: u32,
    a_first: u32,
    a_second: u32,
    mut a: &[u8],
    a_part: u32,
    b_sort: u64,
    b_kind: u32,
    b_first: u32,
    b_second: u32,
    mut b: &[u8],
    b_part: u32,
) -> i32 {
    loop {
        let x = head(a);
        let y = head(b);
        let last = x.len() == a.len() && y.len() == b.len();
        let cmp = k::rc_order_cmp(
            a_sort,
            a_kind,
            a_first,
            a_second,
            x,
            if last { a_part } else { 0 },
            b_sort,
            b_kind,
            b_first,
            b_second,
            y,
            if last { b_part } else { 0 },
        )
        .unwrap();
        if last || cmp != 0 {
            return cmp;
        }
        a = &a[x.len()..];
        b = &b[y.len()..];
    }
}

pub(super) fn candidate(
    name: &k::RcStorageKey,
    held: &[u8],
    view: u64,
    kind: u32,
    a: u32,
    b: u32,
    key: &[u8],
) -> i32 {
    let x = head(held);
    let y = head(key);
    let first = k::rc_storage_compare(name, x, name.view, view, 0, kind, a, b, y, 0).unwrap();
    if first != 0 || (x.len() == held.len() && y.len() == key.len()) {
        return first;
    }
    compare(
        name.view,
        name.tag - 1,
        name.first,
        name.second,
        &held[x.len()..],
        0,
        view,
        kind,
        a,
        b,
        &key[y.len()..],
        0,
    )
}
