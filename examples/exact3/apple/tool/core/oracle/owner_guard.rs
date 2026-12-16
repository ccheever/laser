mod k {
    include!("abi/core.rs");
}
fn main() {
    let args = std::env::args().nth(1).unwrap();
    if args == "empty" {
        assert_eq!(
            k::at_core_step(&mut [], 0, 0, false, false, false, false).unwrap(),
            u32::MAX
        );
    } else {
        let mut job = [0; 3];
        let mut dst = [0; 38];
        let n = k::at_core_next(6, 7, b"x/", b"", b"", &mut job, &mut dst).unwrap();
        assert_eq!(n, 38);
        assert_eq!(&dst[13..], b"x/apps/hello/app.contract");
    }
}
