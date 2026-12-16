include!("abi/controls.rs");
use std::hint::black_box;
fn main() {
    let cases = [
        "image/png",
        "image/",
        "video/*",
        "video/9.a+_Z",
        "text/plain",
        "",
        "IMAGE/jpg",
        "image/a/b",
    ];
    for sample in 0..7 {
        let mut pair = [0; 2];
        for i in 0..2 {
            let k = (i + sample) % 2;
            let now = std::time::Instant::now();
            let mut n = 0;
            for _ in 0..100000 {
                for s in cases {
                    let s = black_box(s);
                    n += if k == 0 {
                        contract_lower::controls::media_accept(s)
                    } else {
                        ffi::cl_controls_media_accept(s.as_bytes()).unwrap()
                    } as u64;
                }
            }
            pair[k] = n;
            println!("{sample} {k} {} {n}", now.elapsed().as_nanos());
        }
        assert_eq!(pair, [300000; 2]);
    }
}
