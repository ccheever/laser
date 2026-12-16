// Run private functions verbatim from the pinned library in this oracle only.
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
include!("private_bodies.rs");

fn main() {
    let mut seed = 37u64;
    for len in [0, 1, 2, 3, 7, 31, 99, 255] {
        let mut data = Vec::new();
        for _ in 0..len {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            data.push((seed >> 27) as u8);
        }
        let app = Path::new(std::ffi::OsStr::from_bytes(&data));
        for start in [0, 1, seed, u64::MAX] {
            let stamp = b"(47, SystemTime { tv_sec: 0, tv_nsec: 123 })";
            let dir = digest(0, &data);
            let session = (digest(dir, stamp) >> 1) | 1;
            println!(
                "[\"digest\",{data:?},{start},{},{},{session}]",
                digest(start, &data),
                identity(app)
            );
        }
    }
}
