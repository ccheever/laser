include!(concat!(env!("K_ABI"), "/style.rs"));
include!(concat!(
    env!("LANE_ROOT"),
    "/laser/examples/exact3/engine/wire/oracle/measure.rs"
));
#[allow(dead_code)]
mod reference {
    include!(concat!(
        env!("LANE_ROOT"),
        "/laser/examples/exact3/engine/style/api/oracle/vectors.rs"
    ));
    pub fn expected(root: u32, s: &str) -> Option<String> {
        rust(root, s)
    }
    pub fn run(f: impl FnMut(u32, String)) {
        cases(f)
    }
    pub fn data(x: u32) -> String {
        row(x).to_string()
    }
}
fn k(root: u32, s: &str) -> Option<String> {
    let mut buf = vec![0; s.len()];
    let mut t = vec![0; 4 * s.len() + 4];
    let mut dst = vec![0; 8 * s.len() + 128];
    let n = ffi::style_codec(root, s.as_bytes(), &mut buf, &mut t, &mut dst).unwrap();
    assert_ne!(n, u32::MAX);
    dst.truncate(n as usize);
    (n > 0).then(|| String::from_utf8(dst).unwrap())
}
fn main() {
    let s = reference::data(3);
    if measure(|laser| {
        let mut n = 0;
        for _ in 0..2000 {
            let s = black_box(&s);
            let v = if laser {
                k(1, s)
            } else {
                reference::expected(1, s)
            }
            .unwrap();
            n += black_box(v).len() as u64;
        }
        n
    }) {
        return;
    }
    let mut count = 0;
    let mut compare = |root, s: String| {
        assert_eq!(k(root, &s), reference::expected(root, &s), "{s}");
        count += 1;
    };
    reference::run(&mut compare);
    let mut seed = 719u32;
    for _ in 0..2000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut s = reference::data(seed);
        compare(1, s.clone());
        let mut i = seed as usize % s.len();
        while !s.is_char_boundary(i) {
            i -= 1
        }
        s.remove(i);
        compare(1, s);
    }
    println!("{count} style results matched");
}
