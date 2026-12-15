//! Materialize the constant Rust method table from the K library.
use laser_motion as k;
fn main() {
    for mode in 0..=1 {
        let mut dst = [0; 32];
        let w = k::motion_engine_links_fmt(mode, &mut dst).unwrap();
        assert_eq!(w.status, 0);
        print!("{}", std::str::from_utf8(&dst[..w.end as usize]).unwrap());
        for op in 0..27 {
            print!(" {}", k::motion_engine_links_dispatch(mode, op).unwrap());
        }
        println!();
    }
}
