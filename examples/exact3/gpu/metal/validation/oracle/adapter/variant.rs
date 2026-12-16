// Each window borrows only the current catalogue. K returns the first
// matching row or the window length. A miss must leave no old row live.
pub(super) fn selected_variant<'a, V>(
    shaders: &'a BTreeMap<(ShaderKey, [u8; 32]), V>,
    key: ShaderKey,
    layouts: Option<&[u8; 32]>,
) -> Option<&'a V> {
    let mut rows = shaders.iter();
    let mut keys = [[0; 64]; 64];
    let mut loans = [None; 64];
    let layout = layouts.map_or(&[][..], |digest| digest.as_slice());
    loop {
        let count = rows.len().min(keys.len());
        for (i, ((shader, digest), value)) in rows.by_ref().take(count).enumerate() {
            let size = gm_keys::gm_library_key(&shader.0, digest, &mut keys[i]).unwrap();
            assert_eq!(size, 64);
            loans[i] = Some(value);
        }
        let selected = gm_visitors::gm_variant_find(
            keys[..count].as_flattened(), &key.0, layout,
        ).unwrap() as usize;
        if selected != count {
            return loans[..count][selected];
        }
        if rows.len() == 0 {
            return None;
        }
    }
}
