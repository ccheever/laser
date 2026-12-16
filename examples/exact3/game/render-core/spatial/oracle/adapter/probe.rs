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
    for i in [0, 1, 2, 3, 4, u32::MAX] {
        assert_eq!(k::rc_arrived(i, &[0, 1, 0, 1]).unwrap(), i == 1 || i == 3);
    }
}
