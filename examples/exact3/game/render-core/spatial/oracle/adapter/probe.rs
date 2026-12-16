mod k {
    include!(concat!(env!("OUT_DIR"), "/witness.rs"));
}
fn main() {
    for a in [0.0f32, -0.0] {
        for b in [0.0f32, -0.0] {
            let (a, b) = std::hint::black_box((a, b));
            let point = |x: f32| k::RcBox3 {
                lo_x: x.to_bits(), hi_x: x.to_bits(),
                ..Default::default()
            };
            let u = k::rc_box_union(&point(a), &point(b), cfg!(target_arch = "aarch64")).unwrap();
            assert_eq!((u.lo_x, u.hi_x), (a.min(b).to_bits(), a.max(b).to_bits()));
        }
    }
    // These exports now run inside the K observer.
    let row=k::RcSpatialMesh{stamp:1,..Default::default()};
    assert_eq!(k::rc_spatial_match_page(&[row],&row,false,&[1,0],0,1).unwrap(),0x100000001);
    assert_eq!(k::rc_rebind(u32::MAX, 1).unwrap(),3);
    assert_eq!(k::rc_spatial_touch(0,1,4,false).unwrap(),0x300000004);
    assert_eq!(k::rc_spatial_refit(0,0,1,false,false).unwrap(),0x100000001);
    assert_eq!(k::rc_spatial_plan(&mut [0;7],0,2,0,1,0).unwrap(),2);
    assert_eq!(k::rc_span_step(0,2,4,true).unwrap(),3<<32);
    for i in [0, 1, 2, 3, 4, u32::MAX] {
        assert_eq!(k::rc_arrived(i, &[0, 1, 0, 1]).unwrap(), i == 1 || i == 3);
    }
}
