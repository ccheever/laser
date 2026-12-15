// Runtime comparison in addition to the compile-time include_str! bridge.
#![allow(dead_code, unused_macros, unused_imports)]
mod text;
fn main() {
    let mut files: Vec<_> = std::fs::read_dir(std::env::args().nth(1).unwrap())
        .unwrap()
        .map(|p| p.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "wgsl"))
        .collect();
    files.sort();
    let mut cases = 0;
    for file in &files {
        let src = std::fs::read_to_string(file).unwrap();
        let n = text::keep(&src, &mut []);
        for cap in [0, 1, n - 1, n, n + 1, src.len() + 1] {
            let mut want = vec![0xa5; cap + 1];
            let mut got = want.clone();
            assert_eq!(text::keep(&src, &mut want[..cap]), n);
            assert_eq!(
                k::g3_keep(src.as_bytes(), &mut got[..cap]).unwrap(),
                n as u64
            );
            assert_eq!(got, want, "{file:?}, capacity {cap}");
            got.fill(0xa5);
            assert_eq!(
                k::g3_shader(src.as_bytes(), true, &mut got[..cap]).unwrap(),
                0
            );
            assert!(got.iter().all(|&b| b == 0xa5));
            want[n.min(cap)..cap].fill(0);
            assert_eq!(
                k::g3_shader(src.as_bytes(), false, &mut got[..cap]).unwrap(),
                n as u64
            );
            assert_eq!(got, want, "{file:?}, capacity {cap}");
            cases += 1;
        }
    }
    println!("{} {cases}", files.len());
}
