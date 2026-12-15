use laser_style as k;
pub(super) fn keys(v: &[(u8, ColorValue)]) -> Vec<u32> {
    v.iter()
        .map(|&(i, c)| {
            u32::from(i)
                | (match c {
                    ColorValue::Role(id) => u32::from(id),
                    _ => 256,
                } << 8)
        })
        .collect()
}
fn selected(v: &[(u8, ColorValue)], initial: usize) -> Vec<(u8, ColorValue)> {
    let mut indices = vec![0; v.len()];
    let n = k::ks_roles_table(&keys(v), initial as u32, &mut indices).unwrap();
    indices[..n as usize]
        .iter()
        .map(|&i| v[i as usize])
        .collect()
}
#[track_caller]
pub fn generation() -> u64 {
    k::ks_roles_generation(reported_generation(), bound().generation()).unwrap()
}
