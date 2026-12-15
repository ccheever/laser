#[test]
fn ah_slop() {
    for slop in [3.25, 0., -0., -0.5, f64::INFINITY, f64::NAN] {
        let session = HybridGestureSession::new(slop);
        let got = session.runtime.platform_feel().unwrap().slop;
        let default = PlatformFeel::android().slop;
        assert_eq!(got, if slop == 3.25 { slop } else { default });
        slop_trace!(slop, default, got);
    }
}
