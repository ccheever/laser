fn sat_preferring(
    a: &Geometry,
    b: &Geometry,
    s: &mut GeoScratch,
    preference: f32,
    screen: Option<f32>,
) -> Patch {
    #[cfg(test)]
    let handicap = s.handicap_separating;
    #[cfg(not(test))]
    let handicap = false;
    let (sa, sb) = (store(a), store(b));
    let n = sa.get(2).copied().unwrap_or(4) as usize + sb.get(2).copied().unwrap_or(4) as usize;
    s.k_poly.resize(n * 3, 0);
    s.k_buffer.resize(n * 3, 0);
    s.k_hits.resize(n * 8, 0);
    let p = k::p3_convex_contact(
        &frame(a),
        sa,
        &frame(b),
        sb,
        preference,
        screen.unwrap_or_default(),
        screen.is_some(),
        handicap,
        &mut s.k_poly,
        &mut s.k_buffer,
        &mut s.k_hits,
    )
    .unwrap();
    assert_eq!(p.status, 0);
    patch(p.patch)
}
