use crate::native_views::NativeViewTail;
pub fn words(items: &[u32]) -> Vec<u8> {
    items.iter().flat_map(|x| x.to_le_bytes()).collect()
}
pub fn decoded(t: &NativeViewTail) -> Vec<u32> {
    let mut out = vec![
        u32::from(t.whole),
        t.removals.len() as u32,
        t.upserts.len() as u32,
    ];
    out.extend(&t.removals);
    let mut at = 13 + t.removals.len() as u32 * 4;
    for row in &t.upserts {
        let tag = row.tag.len() as u32;
        let props = row.props_json.len() as u32;
        out.extend([row.node, at + 8, tag, at + 12 + tag, props]);
        at += 12 + tag + props;
    }
    out
}
pub fn parts(s: &str, tag: &str, props: &str) -> u64 {
    let offset = if tag.len() + 1 < s.len() {
        tag.len() + 1
    } else {
        0
    };
    assert_eq!(tag, &s[..tag.len()]);
    if offset == 0 {
        assert_eq!(props, "{}")
    } else {
        assert_eq!(props, &s[offset..])
    }
    tag.len() as u64 | ((offset as u64) << 32)
}
