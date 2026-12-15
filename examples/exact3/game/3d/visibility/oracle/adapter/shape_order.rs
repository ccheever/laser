pub(super) fn pack(words: [u32; 2]) -> u64 {
    u64::from(words[0]) | (u64::from(words[1]) << 32)
}
// Intern at most two opaque payloads for the duration of one call.
// The renderer's Eq includes generation and owner as well as index.
pub(super) fn loans(old: Option<Record>, payload: Option<PayloadId>) -> (u64, u64, u32, u32) {
    let mut keys = [None, None, None];
    let mut intern = |value: Option<PayloadId>| {
        if let Some(i) = keys.iter().position(|key| *key == value) {
            return i as u32;
        }
        let i = (1..3).find(|i| keys[*i].is_none()).unwrap();
        keys[i] = value;
        i as u32
    };
    let (sort, words, previous) = old
        .map(|r| (r.sort, pack(r.words), intern(r.payload)))
        .unwrap_or_default();
    (sort, words, previous, intern(payload))
}
impl ShapeOrder for () {
    fn put(
        &self,
        out: &mut Records<'_>,
        (owner, part): (&Owner, u32),
        _: u32,
        _: Pose,
        draw: Draw,
        old: Option<Record>,
    ) {
        let (prior, words, previous, payload) = loans(old, draw.payload);
        if g3_native::g3_shape_order_put(
            old.is_some(),
            prior,
            draw.sort,
            words,
            pack(draw.words),
            previous,
            payload,
        )
        .unwrap()
        {
            out.set(owner, part, draw);
        }
    }
}
