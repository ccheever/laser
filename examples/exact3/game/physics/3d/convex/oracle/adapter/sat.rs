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

pub(super) fn probe_screen(g:f32,e:f32,l:f32,best:f32,tol:f32,screen:f32)->bool{
    k::p3_sat_screen(g,e,l,best,tol,screen).unwrap()
}
pub(super) fn probe_lookup(g:&Geometry,id:usize,n:V,p:V)->[u32;9]{
    let r=k::p3_convex_lookup(&frame(g),store(g),id as _,kv(n),kv(p)).unwrap();
    [r.edge.a,r.edge.b,r.edge.u,r.edge.v,r.admitted as u32,r.incident,r.extent.to_bits(),r.feature,r.support]
}
pub(super) fn probe_reach(g:&Geometry)->f32{k::p3_convex_reach(&frame(g),store(g)).unwrap()}
pub(super) fn probe_axis(l:f32,axis:V,i:usize,gap:f32,tol:f32)->(bool,V,f32){
    (k::p3_sat_skip(l).unwrap(),rv(k::p3_sat_direction(kv(axis),i as _).unwrap()),k::p3_sat_edge_score(gap,tol,false).unwrap())
}
