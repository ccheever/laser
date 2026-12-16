use std::{ffi::OsStr, os::unix::ffi::OsStrExt, path::Path};

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn main() {
    let mut paths: Vec<Vec<u8>> = std::env::args().skip(1).map(String::into_bytes).collect();
    paths.extend([vec![], vec![0xff, 0, 0x80], b"a/b/".to_vec(), "日.plan".as_bytes().to_vec()]);
    let mut state = 0xbaad_0345u32;
    for len in 0..32 {
        paths.push((0..len).map(|_| {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            (state >> 24) as u8
        }).collect());
    }
    for p in paths {
        let q = contract::package_admission_path(Path::new(OsStr::from_bytes(&p)));
        println!("path\t{}\t{}", hex(&p), hex(q.as_os_str().as_bytes()));
    }
}
