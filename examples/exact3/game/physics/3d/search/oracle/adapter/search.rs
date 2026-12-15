use group_bridge as ks;

fn plane_time(gap:f32,closing:f32,elapsed:f32,left:f32,error:impl Fn(f32)->f32)->f32{
    let mut state=ks::p3_plane_begin(closing,elapsed).unwrap();
    while state.action!=0{
        state=ks::p3_plane_answer(&state,gap,elapsed,left,error(state.h)).unwrap();
    }
    state.t
}
pub(super) fn approach_side(parts:[&geometry::Part<'_>;2],proxies:[&Proxy;2],_key:ManifoldKey)->Option<V>{
    let [a,b]=proxies.map(|p|&p.placed);
    let r=ks::p3_approach_side(&geometry::k_frame(a),&geometry::k_frame(b),
        geometry::k_store(a),geometry::k_store(b),parts[0].is_mesh(),parts[1].is_mesh()).unwrap();
    r.present.then(||body::rv(r.side))
}
