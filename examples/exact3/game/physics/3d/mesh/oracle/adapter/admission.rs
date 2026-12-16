#[cfg(test)]
pub(super) fn admits(m: &TriMesh3D, i: usize, feature: usize, q: V, n: V) -> bool {
    k::p3_mesh_admission(
        &m.store,
        i.try_into().unwrap(),
        feature.try_into().unwrap(),
        kv(q),
        kv(n),
    )
    .unwrap()
}
