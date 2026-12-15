use gd_tracks::ffi::*;
fn main() {
    let z = GdWide::default();
    let w = GdWide { lo: 1, hi: 0 };
    assert_eq!(gd_share(5, w, z).unwrap(), 0);
    assert_eq!(gd_share(1 << 32, w, z), Err(LaserError::ContractViolation));
    assert_eq!(
        gd_share(1, GdWide { lo: 0, hi: 1 }, z),
        Err(LaserError::ContractViolation)
    );
    println!("3");
}
