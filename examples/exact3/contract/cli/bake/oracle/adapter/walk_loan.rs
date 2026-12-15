use crate::bake::BakedSession;
fn words(a: impl IntoIterator<Item = u32>) -> Vec<u8> {
    a.into_iter().flat_map(u32::to_le_bytes).collect()
}
pub fn forest(r: &BakedSession, ids: impl Iterator<Item = u32>) -> Vec<u8> {
    let mut ids: Vec<_> = ids.collect();
    ids.sort_unstable();
    let n = u32::try_from(ids.len()).unwrap();
    let mut rows = vec![n];
    let mut edges = vec![];
    for id in std::iter::once(0).chain(ids) {
        let list = if id == 0 {
            Some(r.roots())
        } else {
            r.tree().node(id).map(|x| x.children())
        };
        if let Some(children) = list {
            rows.extend([
                u32::try_from(edges.len()).unwrap(),
                u32::try_from(children.len()).unwrap(),
            ]);
            edges.extend(children);
        } else {
            rows.extend([u32::MAX, 0]);
        }
        if id != 0 {
            rows.push(id);
        }
    }
    words(rows.into_iter().chain(edges))
}
pub fn requests(r: &BakedSession, vp: (f32, f32)) -> Vec<u8> {
    let roots = r.roots();
    let mut rows = vec![
        roots.len().try_into().unwrap(),
        0,
        0,
        vp.0.to_bits(),
        vp.1.to_bits(),
    ];
    for id in roots {
        rows.extend([id, r.site_of(id).map_or(!0, |x| x.0)]);
        if id != 0 {
            rows.push(id);
        }
    }
    words(rows)
}
